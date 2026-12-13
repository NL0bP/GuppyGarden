"""Editable armature for the longitudinal body and radial fin grids."""

import bpy
from mathutils import Matrix, Vector


def rig_fish(prefix, collection, body, fins, details, length):
    """Bind the unposed fish in world space. Return its movable armature object."""
    data = bpy.data.armatures.new(f"{prefix} Skeleton")
    rig = bpy.data.objects.new(f"{prefix} Rig", data)
    collection.objects.link(rig)
    rig.show_in_front = True
    data.display_type = "STICK"
    data.show_names = False
    bpy.ops.object.select_all(action="DESELECT")
    rig.select_set(True)
    bpy.context.view_layer.objects.active = rig
    bpy.ops.object.mode_set(mode="EDIT")

    # Keep offsets and the ray grids in the same coordinate system as the body.
    groups = {}

    def bone(name, head, tail, parent, group, deform=True):
        b = data.edit_bones.new(name)
        b.head, b.tail = head, tail
        if (b.tail - b.head).length < 1e-6 * length:
            b.tail = b.head + Vector((-0.005 * length, 0, 0))
        if parent:
            b.parent = data.edit_bones[parent]
        b.use_deform = deform
        b.use_connect = False
        b.align_roll(Vector((0, 0, 1)))
        groups.setdefault(group, []).append(name)
        return name

    master = bone("Body", (0, 0, 0), (length, 0, 0), None, "Body", False)
    sections = ("Head", "Chest", "Belly", "Stem", "Tail")
    joints = (1.0, 0.755, 0.55, 0.36, 0.17, 0.0)
    spine = []
    for i, section in enumerate(sections):
        start, end = joints[i:i + 2]
        spine.append(bone("Spine." + section, (start * length, 0, 0),
                          (end * length, 0, 0), spine[-1] if spine else master, "Body"))

    def spine_weights(x):
        # Blend over the joint, leaving a rigid centre on each vertebra.
        t = x / length
        for i, joint in enumerate(joints[1:-1]):
            w = (joint + 0.075 - t) / 0.15
            if w <= 0:
                return [(spine[i], 1.0)]
            if w < 1:
                w = w * w * (3 - 2 * w)
                return [(spine[i], 1 - w), (spine[i + 1], w)]
        return [(spine[-1], 1.0)]

    ray_names = {}
    for name, (obj, count, nu, nv) in fins.items():
        if count < 2 or nu < count - 1 or nu % (count - 1) or nv < 1:
            raise ValueError(f"{name}: rays must coincide with columns of the fin grid")
        verts = obj.data.vertices
        stride = nv + 1
        step = nu // (count - 1)
        roots = [verts[r * step * stride].co.copy() for r in range(count)]
        tips = [verts[r * step * stride + nv].co.copy() for r in range(count)]
        root = sum(roots, Vector()) / count
        tip = sum(tips, Vector()) / count
        joint = max(spine_weights(root.x), key=lambda pair: pair[1])[0]
        ctrl = bone("Fin." + name, root, root.lerp(tip, 0.49), joint, "Fins", False)
        base, dot, side = name.partition(".")
        ray_names[name] = [
            bone(f"Ray.{base}.{r + 1:02d}{dot}{side}", roots[r], tips[r], ctrl, "Rays." + name)
            for r in range(count)
        ]

    bpy.ops.object.mode_set(mode="OBJECT")
    for group, names in groups.items():
        layer = data.collections.new(group)
        for name in names:
            b = data.bones[name]
            layer.assign(b)
            b.color.palette = {"Body": "THEME04", "Fins": "THEME03"}.get(group, "THEME09")
            pb = rig.pose.bones[name]
            pb.rotation_mode = "XYZ"
            if name != master:
                pb.lock_location = (True, True, True)

    def skin(obj):
        obj.parent = rig
        mod = obj.modifiers.new("Fish skeleton", "ARMATURE")
        mod.object = rig
        # Ordinary linear skinning preserves nonuniform per-ray scaling.
        mod.use_deform_preserve_volume = False
        weights = {}

        def assign(index, influences):
            for name, weight in influences:
                if weight > 0:
                    if name not in weights:
                        weights[name] = obj.vertex_groups.new(name=name)
                    weights[name].add([index], weight, "REPLACE")
        return assign

    bind = skin(body)
    for vertex in body.data.vertices:
        bind(vertex.index, spine_weights(vertex.co.x))

    for name, (obj, count, nu, nv) in fins.items():
        bind = skin(obj)
        rays = ray_names[name]
        step = nu // (count - 1)
        for i in range(nu + 1):
            start = i * (nv + 1)
            root_weights = spine_weights(obj.data.vertices[start].co.x)
            left = min(i // step, count - 2)
            mix = i / step - left
            for j in range(nv + 1):
                # The inserted edge follows the skin exactly. Away from the
                # insertion each vertex follows the two neighbouring rays.
                a = min(1.0, j / (0.22 * nv))
                a *= a * (3 - 2 * a)
                influences = [(key, (1 - a) * w) for key, w in root_weights]
                influences.extend(((rays[left], a * (1 - mix)), (rays[left + 1], a * mix)))
                bind(start + j, influences)

    # A bone parent uses the tail as its origin. Preserve each detail's rest
    # transform, including the scale and rotation of the lenses and iris.
    bpy.context.view_layer.update()
    head = rig.pose.bones[spine[0]]
    rest_inverse = (rig.matrix_world @ head.matrix @ Matrix.Translation((0, head.length, 0))).inverted()
    for obj in details:
        obj.parent = rig
        obj.parent_type = "BONE"
        obj.parent_bone = head.name
        obj.matrix_parent_inverse = rest_inverse
    data.bones.active = data.bones[master]
    return rig

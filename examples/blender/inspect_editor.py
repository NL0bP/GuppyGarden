'''Open the exact full-resolution meshes from the Guppy Garden studio audit.

Run studio_fits_real_profiles with GUPPY_VOLUME_AUDIT_DIR=target first.
blender --background --factory-startup --python-exit-code 1 --python examples/blender/inspect_editor.py -- target ../Guppies.blend
'''
import sys
import struct
from pathlib import Path
import bpy
import numpy as np
from mathutils import Vector

args = sys.argv[sys.argv.index("--") + 1:]
src, output = (Path(arg).resolve() for arg in args)
bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene
scene.name = "Guppy Garden"
scene.view_settings.view_transform = "Standard"
scene.render.resolution_x = 1920
scene.render.resolution_y = 1200
scene.render.resolution_percentage = 100
scene.world = bpy.data.worlds.new("Water")
scene.world.color = (0.023, 0.073, 0.098)
scene.render.film_transparent = True
scene.render.engine = "BLENDER_EEVEE_NEXT"
scene.eevee.taa_render_samples = 32

def material(name, path):
    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    mat.surface_render_method = "DITHERED"
    tree = mat.node_tree
    tree.nodes.clear()
    def node(kind, x, y):
        n = tree.nodes.new("ShaderNode"+kind)
        n.location = x, y
        return n
    tex = node("TexImage", -820, 240)
    tex.image = bpy.data.images.load(str(path))
    tex.image.pack()
    vc = node("VertexColor", -780, -50)
    vc.layer_name = "Pigment"
    rgb = node("MixRGB", -420, 230)
    rgb.blend_type = "MULTIPLY"
    rgb.inputs[0].default_value = 1.
    alpha = node("Math", -420, -90)
    alpha.operation = "MULTIPLY"
    emit = node("Emission", -170, 250)
    clear = node("BsdfTransparent", -170, 40)
    mix = node("MixShader", 50, 180)
    out = node("OutputMaterial", 290, 180)
    link = tree.links.new
    for i, n in enumerate([tex, vc]):
        link(n.outputs["Color"], rgb.inputs[i+1])
        link(n.outputs["Alpha"], alpha.inputs[i])
    link(rgb.outputs[0], emit.inputs[0])
    link(alpha.outputs[0], mix.inputs[0])
    link(clear.outputs[0], mix.inputs[1])
    link(emit.outputs[0], mix.inputs[2])
    link(mix.outputs[0], out.inputs[0])
    return mat

def build(sex, name, z):
    col = bpy.data.collections.new(name)
    scene.collection.children.link(col)
    parent = bpy.data.objects.new(name, None)
    parent.empty_display_size = 0.02
    parent.location = (0,0,z)
    col.objects.link(parent)
    mat = material(name,src/f"studio-skin-{sex}.png")
    # The gill cover is coplanar with the cheek at both seams. A dithered
    # depth prepass there can reject the skin behind a transparent fragment.
    # Draw those faces and the thin fin membranes in the alpha pass.
    membrane = mat.copy()
    membrane.name = name + " • Перепонки"
    membrane.surface_render_method = "BLENDED"
    data = (src/f"studio-{sex}.mesh").read_bytes()
    i = count = 0
    while i < len(data):
        size = data[i]
        part = name+" • "+data[i+1:i+size+1].decode()
        i += size+1
        nv, ni = struct.unpack_from("<II", data, i)
        i += 8
        pts = np.frombuffer(data, dtype=[("xyz","<3f4"),("uv","<2f4"),("rgba","4u1")],count=nv,offset=i)
        i += nv*24
        faces = np.frombuffer(data, dtype="<i4", count=ni,offset=i).copy()
        i += ni*4
        assert faces.max() < nv and np.isfinite(pts["xyz"]).all()
        mesh = bpy.data.meshes.new(part)
        mesh.vertices.add(nv)
        mesh.vertices.foreach_set("co",pts["xyz"].copy().ravel())
        mesh.loops.add(ni)
        mesh.loops.foreach_set("vertex_index",faces)
        mesh.polygons.add(ni//3)
        mesh.polygons.foreach_set("loop_start",np.arange(0,ni,3,dtype=np.int32))
        mesh.update(calc_edges=True)
        uv = mesh.uv_layers.new(name="Skin")
        uv.data.foreach_set("uv",pts["uv"][faces].ravel())
        pigment = mesh.color_attributes.new(name="Pigment",type="BYTE_COLOR",domain="POINT")
        pigment.data.foreach_set("color_srgb",(pts["rgba"].astype(np.float32)/255.).ravel())
        mesh.polygons.foreach_set("use_smooth",np.ones(ni//3,dtype=bool))
        if mesh.validate(verbose=False):
            raise ValueError(f"Invalid surface: {part}")
        if part.endswith(" • Body"):
            mesh.materials.append(mat)
            mesh.materials.append(membrane)
            translucent = (pts["rgba"][faces,3] < 255).reshape(-1,3).any(axis=1)
            mesh.polygons.foreach_set("material_index",translucent.astype(np.int32))
        else:
            mesh.materials.append(membrane)
        obj = bpy.data.objects.new(part,mesh)
        col.objects.link(obj)
        obj.parent = parent
        count += len(mesh.polygons)
    print(name, count, "triangles", len(col.objects)-1, "parts")
    return parent

def camera(name, center, eye, scale):
    obj = bpy.data.objects.new(name,bpy.data.cameras.new(name))
    scene.collection.objects.link(obj)
    obj.location = Vector(eye)
    obj.rotation_euler = (Vector(center)-obj.location).to_track_quat("-Z","Y").to_euler()
    obj.data.type = "ORTHO"
    obj.data.ortho_scale = scale
    obj.data.display_size = 0.12
    return obj

build("Dam","Самка",0.48)
build("Sire","Самец",-0.34)
scene.camera = camera("Обе рыбы",(0.16,0,-0.03),(0.16,-5,-0.03),2.78)
for name,center in [("Самка",(0.36,0,0.48)),("Самец",(0.16,0,-0.34))]:
    for view,delta in [("Профиль",(0,-5,0)),("Разворот",(3.4,-5,-2.)),("Спереди",(5,0,0)),("Сверху",(0,0,5))]:
        camera(name+" • "+view,center,Vector(center)+Vector(delta),1.85)

# The plate remains separate from the model. Solve scale and camera roll
# using the two anatomical landmarks; never stretch the mesh to the plate.
def plate(label, sex, path, mouth, stem, yaw=0., tilt=0.):
    from math import cos, sin, atan2
    from mathutils import Matrix
    if not path.exists():
        return
    img = bpy.data.images.load(str(path))
    img.pack()
    width, height = img.size
    right = Vector((cos(yaw),sin(yaw),0))
    up = Vector((-sin(yaw)*sin(tilt),cos(yaw)*sin(tilt),cos(tilt)))
    back = right.cross(up)
    female = sex == "Dam"
    base = Vector((0,0,(0.48-0.013) if female else -0.34))
    lip = Vector((0.996,0,(0.48+0.019) if female else (-0.34+0.0265)))
    a = Vector((right.dot(lip-base),up.dot(lip-base)))
    b = Vector((mouth[0]-stem[0],stem[1]-mouth[1]))
    angle = atan2(b.y,b.x)-atan2(a.y,a.x)
    right,up = right*cos(angle)-up*sin(angle), right*sin(angle)+up*cos(angle)
    world_per_px = a.length / b.length
    offset = right*(stem[0]-width/2)+up*(height/2-stem[1])
    center = base-offset*world_per_px
    scale = max(width,height*1.6)*world_per_px
    obj=camera(label,center,center+5*back,scale)
    obj.rotation_euler=Matrix((right,up,back)).transposed().to_euler()
    data=obj.data
    data.show_background_images=True
    bg=data.background_images.new()
    bg.image=img
    bg.frame_method="FIT"
    bg.display_depth="FRONT"
    bg.alpha=0.48

assets = Path(__file__).resolve().parents[2]/"assets"
plate("01 • Самка • Исходное фото","Dam",assets/"guppy-female.png",(1018,144),(214,175))
plate("02 • Самец • Исходное фото","Sire",assets/"guppy-male.png",(1019,241),(410,256))
# Optional frames at the indicated local offsets in the bundled video clips.
plate("03 • Red Endler • 54 + 0.25","Dam",src/"frame-0.jpg",(497,249),(101,290))
plate("04 • Red Endler • 54 + 3.75","Dam",src/"frame-1.jpg",(455,293),(877,295),3.14159265)
plate("05 • White Mosaic • 600 + 3.25","Dam",src/"frame-2.jpg",(232,220),(430,338),2.53,-0.56)
plate("06 • Red Lace • 234 + 5.25","Sire",src/"frame-3.jpg",(710,139),(519,177))
plate("07 • Red Lace • 234 + 5.75","Sire",src/"frame-4.jpg",(682,149),(574,210),0.64,-0.56)
for area in bpy.context.screen.areas:
    if area.type == "VIEW_3D":
        view = area.spaces.active
        view.overlay.show_overlays = False
        view.region_3d.view_perspective = "CAMERA"
        view.shading.type = "MATERIAL"
        view.region_3d.view_camera_zoom = 6.
bpy.context.preferences.filepaths.save_version = 0
bpy.ops.wm.save_as_mainfile(filepath=str(output),compress=True)

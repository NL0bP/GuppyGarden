"""Original guppy loft and ray fans. Run in Blender 4.5 with --factory-startup."""
import json
import sys
import argparse
from math import sin, cos, pi, exp, radians
from pathlib import Path
import bpy
import numpy as np
from mathutils import Vector

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.dont_write_bytecode = True
from guppy_skin import skin, solid, pigment_controls
from guppy_rig import rig_fish
import guppy_outline
import guppy_delta

# Tail to mouth. Each cross-section has independent top, bottom and half-breadth.
# Longitudinal and vertical proportions measured against the project's two side views.
MALE = [
    (0,.061,-.059,.002),(.024,.068,-.066,.018),(.08,.069,-.066,.029),
    (.17,.072,-.067,.038),(.29,.089,-.079,.054),(.40,.109,-.100,.067),
    (.49,.118,-.119,.077),(.58,.116,-.127,.084),(.67,.107,-.126,.087),
    (.74,.096,-.111,.086),(.80,.087,-.098,.085),(.84,.079,-.086,.083),
    (.887,.069,-.075,.080),(.935,.060,-.051,.077),(.97,.051,-.023,.074),
    (.987,.045,-.005,.071),(.997,.041,.005,.069),(1,.0415,.0085,.068)]
FEMALE = [
    (0,.064,-.067,.002),(.025,.069,-.072,.018),(.108,.069,-.063,.031),
    (.20,.080,-.057,.043),(.268,.098,-.066,.058),(.34,.119,-.098,.079),
    (.43,.136,-.144,.099),(.53,.139,-.166,.112),(.61,.133,-.162,.113),
    (.70,.118,-.142,.105),(.78,.101,-.107,.094),(.825,.092,-.084,.089),
    (.873,.081,-.077,.086),(.916,.074,-.061,.083),(.96,.062,-.029,.079),
    (.982,.054,-.006,.076),(.996,.048,.010,.073),(1,.0485,.0155,.072)]


def spline(rows, x):
    """Cubic Hermite interpolation with tangents in the original parameter."""
    i = max(0, min(len(rows)-2, next((k-1 for k,r in enumerate(rows) if r[0] > x), len(rows)-2)))
    a, b = rows[i:i+2]
    p, q = rows[max(0,i-1)], rows[min(len(rows)-1,i+2)]
    h = b[0]-a[0]
    t = min(1,max(0,(x-a[0])/h))
    return tuple(a[k]+(b[k]-a[k])*t*t*(3-2*t)+h*t*(1-t)*(
        (1-t)*(b[k]-p[k])/(b[0]-p[0])-t*(q[k]-a[k])/(q[0]-a[0]))
        for k in range(1,len(a)))


def contour(rows,t):
    return spline([(i/(len(rows)-1),*r) for i,r in enumerate(rows)],t)


def mesh(name, verts, faces, uv, mat, coll):
    m = bpy.data.meshes.new(name)
    m.from_pydata(verts,[],faces)
    m.update()
    obj = bpy.data.objects.new(name,m)
    coll.objects.link(obj)
    m.materials.append(mat)
    m.polygons.foreach_set('use_smooth',np.ones(len(faces),dtype=bool))
    layer = m.uv_layers.new(name='Surface')
    indices = np.empty(len(m.loops),dtype=np.int32)
    m.loops.foreach_get('vertex_index',indices)
    layer.data.foreach_set('uv',np.asarray(uv,dtype=np.float32)[indices].ravel())
    return obj


def grid(n,m):
    return [(a,a+m+1,a+m+2,a+1) for i in range(n) for j in range(m)
            for a in [i*(m+1)+j]]


class Guppy:
    def __init__(self, data):
        self.data = data
        self.name = data['id']
        self.female = data['sex']=='female'
        self.traced = {'outline':guppy_outline,'delta':guppy_delta}.get(data.get('profile'))
        self.L = data['body_length_mm']/10
        self.coll = bpy.data.collections.new(self.name)
        bpy.context.scene.collection.children.link(self.coll)
        self.details, self.fins = [], {}
        self.body = self.loft()
        self.head()
        if self.traced:
            self.traced.fins(self,contour)
        else:
            self.tail()
            self.dorsal()
            self.lower()
            for side in (-1,1):
                self.paired(side,True)
                self.paired(side,False)
        self.rig = rig_fish(self.name,self.coll,self.body,self.fins,self.details,self.L)
        for obj in [self.body]+[fin[0] for fin in self.fins.values()]:
            pigment_controls(obj)
            obj.update_tag()
        bpy.context.view_layer.update()
        bpy.context.scene.frame_set(1)
        self.rig['Phenotype'] = json.dumps(data,ensure_ascii=False)
        self.rig['Standard length (mm)'] = data['body_length_mm']

    def section(self,x):
        if self.traced:
            top,bot,w = spline(self.traced.PROFILE,x)
            depth,breadth = (29,18.4) if self.traced==guppy_delta else (37,22.3)
            fac = self.data['body_depth_pct']/depth
            width = self.data.get('body_width_pct',breadth)/breadth
            return top*fac,bot*fac,w*width
        top,bot,w = spline(FEMALE if self.female else MALE,x)
        fac = self.data['body_depth_pct']/(30.5 if self.female else 24.5)
        breadth = self.data.get('body_width_pct',22.6 if self.female else 17.4)
        w *= breadth/(22.6 if self.female else 17.4)
        w *= 1+(self.data.get('head_width_pct',100)/100-1)*min(1,max(0,(x-.71)/.15))
        return top*fac,bot*fac,w

    def lateral(self,x,h,w):
        # A fuller lower abdomen and a rounded, broad muzzle. Keep the same
        # surface equation for the attached eyes, gill covers and fin bases.
        skull = min(1,max(0,(x-.785)/.16))
        belly = exp(-((x-.545)/.21)**2)
        tilt = .043-.14*belly if self.female else .034
        breadth = w*max(0,1-h*h)**(.5-.105*skull)*(1+tilt*h)
        # A shallow cheek rim, recessed jaw hinge and rounded brow.
        # Opercular plate: broad cheek, rolled edge and recessed gill slit.
        # Its trailing margin turns under the eye, just ahead of the fin.
        r = (((x-.861)/.096)**2+((h+.045)/.858)**2)**.5
        mask = min(1,max(0,(.874-x)/.024))*min(1,max(0,(.21-h)/.25))
        if self.traced==guppy_outline and .58 < x < .88:
            t,b,_ = self.section(x)
            z = (t+b+h*(t-b))*.5
            r = (((x-.831)/.154)**2+((z+.008)/.119)**2)**.5
            mask = min(1,max(0,(.84-x)/.033))*min(1,max(0,(.014-z)/.023))
        cover = mask*(.068*exp(-((r-.76)/.36)**2)
                      +.071*exp(-((r-.92)/.09)**2)-.075*exp(-((r-1.06)/.077)**2))
        jaw = .079*exp(-((x-.936)/.035)**2-((h+.62)/.28)**2)
        brow = .036*exp(-((x-.91)/.054)**2-((h-.51)/.22)**2)
        return breadth*(1+cover-jaw+brow)

    def point(self,x,z,s,offset=0):
        top,bot,w = self.section(x)
        h = (2*z-top-bot)/(top-bot)
        xx,dz = self.muzzle(x,h)
        return Vector((xx,s*(self.lateral(x,h,w)+offset),z+dz))

    @staticmethod
    def muzzle(x,h):
        # Side contour at 0:24, NDJG0lssRGY. The lower jaw leads the upper
        # and rolls up at the tip. Both the flank and the crease use this map.
        corner = max(0,(x-.935)/.065)**2
        return (x-corner*(.010+.015*(1-h*h)+.007*h),
                corner*.0015*(1-h*h))

    def loft(self):
        n,m = 184,96
        verts,uv = [],[]
        for i in range(n+1):
            x = .5-.5*cos(pi*i/n)
            top,bot,w = self.section(x)
            for j in range(m):
                a = 2*pi*j/m
                h = sin(a)
                z = (top+bot+h*(top-bot))/2
                y = (-1 if cos(a)<0 else 1)*self.lateral(x,h,w)
                joint = .041*(1-h*h)*exp(-(x/.068)**2)
                if self.traced==guppy_outline:
                    joint -= .037*max(0,-h)**3*exp(-(x/.066)**2)
                elif self.traced==guppy_delta:
                    joint *= .34
                xx,dz = self.muzzle(x,h)
                verts.append((self.L*(xx-joint),self.L*y,self.L*(z+dz)))
                uv.append((x,(1+h)/2))
        # Roll the lip edges inward and close the mesh at the back of the gape.
        # Rings 0..184 remain the game export surface.
        tip = (top+bot)*.5-.0035
        # Cross-section of an upturned opening, from outer rim into the
        # throat. The inner rings recede downwards behind the lower jaw.
        # Independent rounded upper and lower rolls at the centreline.
        # Upper x, upper z, lower x, lower z, shared commissure width.
        profile = [(.983,top-tip,.997,bot-tip,1.),
                   (.988,.0240,1.003,-.0125,.999),
                   (.993,.0216,1.007,-.0090,.994),
                   (.995,.0155,1.008,-.0030,.984),
                   (.994,.0100,1.006,.0016,.972),
                   (.991,.0064,1.001,.0036,.960),
                   (.988,.0037,.995,.0016,.938),
                   (.985,-.0010,.990,-.0030,.900),
                   (.980,-.008,.982,-.009,.840)]
        rings = [contour(profile,i/32) for i in range(1,33)]
        for ux,uz,lx,lz,radius in rings:
            for j in range(m):
                a = 2*pi*j/m
                q,h = cos(a),sin(a)
                # The two inner edges follow one straight transverse line.
                # Round the rolls right up to the lateral corners of the gape.
                rise = (uz+lz)*.5
                edge = h*(1+.36*q*q)
                v = tip+rise+(uz-lz)*.5*edge+(.005-rise)*q*q
                x = (ux+lx)*.5+(ux-lx)*.5*h-((ux+lx)*.5-.975)*q*q
                verts.append((self.L*x,self.L*w*radius*q,self.L*v))
                uv.append((1,.52+h*.25))
        n += len(rings)
        faces = []
        for i in range(n):
            for j in range(m):
                a,b = i*m+j,i*m+(j+1)%m
                faces.append((a,b,b+m,a+m))
        faces.extend([tuple(reversed(range(m))),tuple(range(n*m,(n+1)*m))])
        obj = mesh(self.name+' · Body',verts,faces,uv,skin(self.data,'Body'),self.coll)
        # Keep the skin's fine pigmentation through both rolls. The tint
        # increases towards the lip edge without a hard material seam.
        lip = obj.data.attributes.new('Lip','FLOAT','POINT')
        for i in range(len(rings)):
            for j in range(m):
                lip.data[(n-len(rings)+1+i)*m+j].value = min(.67,(i+1)*.056)
        obj.data.materials.append(solid('Oral cavity',[66,35,28],.58,.01))
        for face in list(obj.data.polygons)[(n-12)*m:n*m]:
            face.material_index = 1
        obj.data.polygons[-1].material_index = 1
        # Second UV set is confined to clean patches between the peduncle
        # and pectoral insertion. No photographed fin enters this projection.
        samples = []
        cheeks = []
        for x,h in uv:
            cols = 242+abs(((x*825+402)%802)-401)
            upper = np.interp(cols,[242,363,465,590,643],[127,108,76,61,65])
            lower = np.interp(cols,[242,363,465,590,643],[203,207,189,257,253])
            samples.append((cols/1024,1-(lower+(upper-lower)*h)/320))
            cheeks.append(((810+87*min(1,max(0,(x-.759)/.128)))/1024,
                           1-(211-103*h)/320))
        for name,points in [('Flank detail',samples),('Cheek detail',cheeks)]:
            layer = obj.data.uv_layers.new(name=name)
            for loop in obj.data.loops:
                layer.data[loop.index].uv = points[loop.vertex_index]
        obj.data.uv_layers.active_index = 0
        obj.data.uv_layers[0].active_render = True
        return obj

    def ellipsoid(self,name,pos,radii,material,tilt=0):
        bpy.ops.mesh.primitive_uv_sphere_add(segments=48,ring_count=28,location=pos*self.L)
        o = bpy.context.object
        o.name = self.name+' · '+name
        for c in list(o.users_collection):
            c.objects.unlink(o)
        self.coll.objects.link(o)
        o.scale = Vector(radii)*self.L
        o.rotation_euler.z = tilt
        o.data.materials.append(material)
        for f in o.data.polygons:
            f.use_smooth = True
        self.details.append(o)

    def line(self,name,pts,thickness,mat):
        curve = bpy.data.curves.new(self.name+' · '+name,'CURVE')
        curve.dimensions = '3D'
        curve.bevel_depth = thickness*self.L
        curve.bevel_resolution = 2
        sp = curve.splines.new('POLY')
        sp.points.add(len(pts)-1)
        for i,(p,v) in enumerate(zip(sp.points,pts)):
            p.co = (*(v*self.L),1)
            p.radius = .15+.85*sin(pi*i/(len(pts)-1))**.45
        o = bpy.data.objects.new(curve.name,curve)
        self.coll.objects.link(o)
        o.data.materials.append(mat)
        self.details.append(o)

    def eye(self,x,z,s,r,mat):
        # Continuously curved cornea seated in the orbit, without stacked discs.
        verts,uv,faces = [],[],[]
        for i in range(25):
            t = i/24
            for j in range(64):
                a = 2*pi*j/64
                dx,dz = t*cos(a),t*sin(a)
                xx,zz = x+r*dx,z+r*dz
                offset = r*(.305*(1-t*t)+.035*exp(-((t-.815)/.105)**2)-.018)
                p = self.point(xx,zz,s,offset)
                verts.append(p*self.L)
                uv.append(((937+32*dx)/1024,1-(146-32*dz)/320))
                if i:
                    b = i*64+j
                    c = i*64+(j+1)%64
                    face = (b-64,b,c,c-64)
                    faces.append(face if s<0 else face[::-1])
        # Collapse the pole to one shared vertex.
        verts,uv = verts[63:],uv[63:]
        faces = [tuple(dict.fromkeys(max(0,k-63) for k in f)) for f in faces]
        self.details.append(mesh(self.name+' · Eye',verts,faces,uv,mat,self.coll))

    def head(self):
        from guppy_skin import cornea
        dark = solid('Lip shadow',[71,45,33],.56,.04)
        for s in (-1,1):
            # The cleft wraps down the side into the corner of the mouth.
            # The second, shallower crease returns towards the upper lip.
            for fork in (False,True):
                pts = []
                guide = ([(.995,-.32),(.994,-.10),(.992,.10)] if fork else
                         [(1,0),(.998,-.16),(.995,-.32),(.989,-.45),(.983,-.55)])
                for i in range(24):
                    x,h = contour(guide,i/23)
                    a,b,w = self.section(x)
                    xx,dz = self.muzzle(x,h)
                    pts.append(Vector((xx,s*(self.lateral(x,h,w)+.0001),(a+b+h*(a-b))*.5+dz)))
                self.line('Gape',pts,.00024 if fork else .00072,dark)
            x = .902 if self.female else .891
            t,b,_ = self.section(x)
            z = b+.512*(t-b)
            r = (.037 if self.female else .036)*self.data.get('eye_pct',100)/100
            if self.traced==guppy_outline:
                x,z,r = .850,-.002,.041*self.data.get('eye_pct',100)/100
            elif self.traced==guppy_delta:
                x,z,r = .888,-.034,.040*self.data.get('eye_pct',100)/100
            self.eye(x,z,s,r,cornea())
            t,b,w = self.section(.964)
            self.ellipsoid('Naris',self.point(.964,b+.75*(t-b),s,.0001),
                           (.0023,.0011,.0016),dark,-s*.47)

    def fan(self,name,count,bounds,bow):
        nu,nv = (count-1)*10,44
        params = self.data.get('fins',{}).get(name,{})
        rays = params.get('rays',[1]*count)
        if len(rays)!=count or min(rays)<=0:
            raise ValueError(f'{name} needs {count} positive ray lengths')
        scale = params.get('scale',1)
        verts,uv = [],[]
        for i in range(nu+1):
            u = i/nu
            p,q = bounds(u)
            delta = q-p
            delta.x *= params.get('length',1)
            delta.z *= params.get('height',1)
            delta.y *= params.get('width',1)
            phase = u*(count-1)
            k = min(count-2,int(phase))
            f = phase-k
            fac = scale*(rays[k]+(rays[k+1]-rays[k])*f)
            fac *= 1-.014*sin(phase*pi)**2+.006*sin(11*phase)
            for j in range(nv+1):
                v = j/nv
                pos = p+delta*(v*fac)
                pos.y += bow*scale*(sin(pi*v)*.38+v**1.7*(
                    .66*sin(7*u+1.6*v)+.19*sin(18*u-v)+.055*cos(phase*2*pi)))
                pos.z += .012*delta.length*sin(pi*v)*sin(9*u)
                if self.traced==guppy_delta and name in ('Dorsal','Caudal'):
                    if name=='Dorsal':
                        pos.x -= .019*sin(pi*v)*exp(-7*u)
                elif self.traced and name=='Dorsal':
                    pos.z -= .028*scale*sin(pi*v)*exp(-6*u)
                elif self.traced and name=='Caudal':
                    pos.z += .06*scale*sin(pi*v)*(1-2*u)**3
                elif name=='Dorsal':
                    pos.z += .19*abs(delta.z)*sin(pi*v)*exp(-4*u)
                elif name=='Caudal':
                    pos.z += .012*delta.length*sin(pi*v)*(2*u-1)
                    if self.female:
                        pos.z += .029*scale*sin(pi*v)*((1-u)**4+u**4)
                verts.append(tuple(pos*self.L))
                uv.append((u,v))
        obj = mesh(self.name+' · '+name,verts,grid(nu,nv),uv,
                   skin(self.data,name,count),self.coll)
        obj['Rays'] = count
        self.fins[name] = (obj,count,nu,nv)

    def tail(self):
        d = self.data
        form = d['tail_form']
        length = d['tail_length']/100
        opening = radians(d['tail_angle']/2)
        top,bot,_ = self.section(.011)
        def bounds(u):
            q = 1-2*u
            a = abs(q)
            p = Vector((.012+.019*a*a,0,(top+bot)*.5+q*(top-bot)*.48))
            # Radius of the rear edge, with rounded corners and swept sword tips.
            profiles = {'Fan':(.70,.98),'Triangle':(.83,1.0),'AcuteFan':(.94,1.0),
                'Round':(.33,.90),'Spade':(.46,.97),'Spear':(.25,.68),
                'Flag':(.83,.82),'Skirt':(.85,1.02)}
            corner,spread = profiles.get(form,(.66,.94))
            dx = 1-(1-corner)*a**(1.25 if form=='Spear' else 3.2)
            z = sin(q*1.30)/sin(1.30)
            if form=='Round':
                dx = .29+.71*cos(1.48*q)
                z = sin(q*1.48)
            if form in ('DoubleSword','LowerSword','UpperSword','Lyre','Needle'):
                blade = (form=='DoubleSword' or (form=='LowerSword' and q<0)
                         or (form=='UpperSword' and q>0))
                ext = exp(-((a-.94)/.139)**2) if blade else 0
                if form=='Needle':
                    ext = exp(-(a/.12)**2)
                if form=='Lyre':
                    ext = a**3
                dx = .39-.129*a*a+(.61+.129*a*a)*ext
                z = q*(.59+.42*ext)
            if form=='Skirt':
                dx = .84+.16*a**2
            if form=='Flag':
                dx -= .13*(1-q)
            half = length*sin(opening)*spread
            tilt = radians(d.get('tail_drop_deg',0))
            tip = Vector((-length*dx*cos(tilt)-half*z*sin(tilt),.025*sin(4*u)*length,
                          half*z*cos(tilt)-length*dx*sin(tilt)))
            return p,tip
        self.fan('Caudal',19,bounds,.062*length)

    def dorsal(self):
        d = self.data
        form = d['dorsal_form']
        length = d['dorsal_length_pct']/100
        height = d['dorsal_height_pct']/100
        # First ray faces forward. The following rays sweep over the peduncle.
        anchor = .602 if self.female else .54
        span = min(.172,length*.48)
        forms = {'Natural':(.64,1,.76),'CompactRound':(.68,.88,.86),'TallFan':(.64,1.15,.66),
                 'PhoenixRibbon':(.46,.86,.54),'BlueGrassFan':(.61,.91,.64),
                 'HalfBlackSail':(.55,1.03,.44),'SilverLow':(.60,.54,.92),
                 'Pointed':(.39,1,1.4),'BroadBlunt':(.65,.94,.33),'LongRounded':(.47,.67,.75),
                 'Halfmoon':(.67,1,.50),'CurvedPointed':(.35,.91,1.18),'ShortRounded':(.76,.80,.85)}
        sweep,amp,power = forms[form]
        def bounds(u):
            x = anchor-u*span
            p = Vector((x,0,self.section(x)[0]-.003))
            dx = (sweep+(1-sweep)*sin(u*pi*.72))*length
            if form in ('Pointed','CurvedPointed'):
                dx = length*(.96+.04*sin(pi*u)-.24*u)
            z = self.section(max(0,anchor-dx))[0]
            z += height*amp*((1-u**1.48)**power*.89+.088)
            if form=='Natural':
                rx,rz = contour([(.38,.855),(.534,.993),(.71,1),(.88,.82),
                                 (.99,.565),(1,.40),(.98,.255),(.93,.103),(.88,-.08)],u)
                dx = length*rx
                z = self.section(max(0,anchor-dx))[0]+height*rz
            return p,Vector((anchor-dx,0,z))
        self.fan('Dorsal',8,bounds,.055*length)

    def lower(self):
        fac = self.data['anal_scale_pct']/100
        def bounds(u):
            if self.female:
                x = .39-u*.10
                z = self.section(x)[1]+.002
                p = Vector((x,0,z))
                tx,tz = contour([(.355,-.159),(.319,-.186),(.284,-.18),
                                 (.275,-.144),(.293,-.084)],u)
                tz *= self.data['body_depth_pct']/30.5
            else:
                x = .433-.063*u
                p = Vector((x,0,self.section(x)[1]+.002))
                tx,dz = contour([(.296,-.019),(.251,-.016),(.181,-.017),
                                 (.169,-.013),(.174,-.006),(.234,-.005),
                                 (.249,.010),(.274,.014),(.302,.010)],u)
                tz = self.section(.433)[1]+dz
            return p,p+(Vector((tx,0,tz))-p)*fac
        self.fan('Anal',9,bounds,.007)

    def paired(self,s,chest):
        key = 'Pectoral' if chest else 'Pelvic'
        name = key+('.L' if s<0 else '.R')
        d = self.data
        scale = d[key.lower()+'_scale_pct']/100
        dumbo = chest and d['ornaments'] & (1<<18)
        if dumbo:
            scale *= 1.55
        if not chest and d['ornaments'] & (1<<24):
            scale *= 1.6
        def bounds(u):
            if chest:
                x = .767-.022*u-.008*sin(pi*u)
                t,b,_ = self.section(x)
                z = b+(.567-.189*u)*(t-b)
                p = self.point(x,z,s,-.001)
                dx,dy,dz = contour([(-.091,.084,.064),(-.121,.105,.060),
                                    (-.147,.112,.040),(-.157,.109,.014),
                                    (-.153,.092,-.009),(-.124,.061,-.027),
                                    (-.057,.032,-.025)],u)
                if dumbo:
                    dz *= 1.37
            else:
                x = (.51 if self.female else .532)-u*.046
                t,b,w = self.section(x)
                z = b+(.055+.02*u)*(t-b)
                p = self.point(x,z,s,-.001)
                dx,dz = contour([(-.059,-.023),(-.091,-.04),(-.121,-.047),
                                 (-.13,-.033),(-.104,-.010)],u)
                dy = .025+.016*sin(pi*u)
                if self.female:
                    dx *= .75
                    dy *= .73
            return p, p+scale*Vector((dx,s*dy,dz))
        self.fan(name,13 if chest else 5,bounds,s*(.013 if chest else .005))


def look(obj,at):
    obj.rotation_euler = (Vector(at)-obj.location).to_track_quat('-Z','Y').to_euler()


def setup():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    s = bpy.context.scene
    s.unit_settings.system = 'METRIC'
    s.unit_settings.scale_length = .01
    s.unit_settings.length_unit = 'MILLIMETERS'
    s.render.engine = 'CYCLES'
    s.cycles.samples = 12
    s.cycles.max_bounces = 3
    s.cycles.use_denoising = True
    s.render.image_settings.file_format = 'PNG'
    s.view_settings.view_transform = 'AgX'
    s.view_settings.look = 'AgX - Medium High Contrast'
    s.world = bpy.data.worlds.new('Deep water')
    s.world.use_nodes = True
    bg = s.world.node_tree.nodes.get('Background')
    bg.inputs[0].default_value = (.20,.26,.32,1)
    bg.inputs[1].default_value = .46
    # Camera background is independent of the ambient light.
    tree = s.world.node_tree
    path = tree.nodes.new('ShaderNodeLightPath')
    mix = tree.nodes.new('ShaderNodeMixRGB')
    tree.links.new(path.outputs[0],mix.inputs[0])
    mix.inputs[1].default_value = (.22,.27,.34,1)
    mix.inputs[2].default_value = (.019,.047,.067,1)
    tree.links.new(mix.outputs[0],bg.inputs[0])
    for name,p,energy,size,c in [
        ('Window',(2,-3.6,4.2),275,3.8,(1,.94,.85)),
        ('Front water',(6.2,.7,.25),235,4.3,(.88,.97,1)),
        ('Sky',(-1,1.8,3.6),430,3.2,(.69,.84,1)),
        ('Bounce',(2.4,-3.4,-1.7),202,3.3,(.71,.96,1)),
        ('Back',(0,3,-.6),155,3.0,(1,.87,.69))]:
        light = bpy.data.lights.new(name,'AREA')
        light.energy,light.size,light.color = energy,size,c
        light.shape = 'DISK'
        o = bpy.data.objects.new(name,light)
        s.collection.objects.link(o)
        o.location = p
        look(o,(.6,0,0))
    c = bpy.data.cameras.new('Portrait')
    c.type = 'ORTHO'
    cam = bpy.data.objects.new('Portrait',c)
    s.collection.objects.link(cam)
    s.camera = cam
    return s


def frame(scene,fish,view,width):
    bpy.context.view_layer.update()
    cam = scene.camera
    if fish[0].traced and view in ('opposite','pair'):
        # Orthographic registration in drawing pixels, facing left.
        g = fish[0]
        w,h = g.traced.SIZE
        center = g.rig.location+g.traced.image_point(w/2,h/2)*g.L
        cam.location = center+Vector((0,12,0))
        look(cam,center)
        cam.data.ortho_scale = w*g.L/g.traced.LENGTH
        scene.render.resolution_x = width
        scene.render.resolution_y = round(width*h/w)
        return
    direction = {'side':(0,-1,0),'oblique':(.66,-1,.27),'front':(1,0,0),
                 'back':(-1,0,0),'opposite':(0,1,0),'turn':(1,-.43,.35),
                 'approach':(1,0,.19 if fish[0].female else .43),
                 'top':(0,0,1),'below':(0,0,-1),'pair':(0,-1,0)}[view]
    cam.location = Vector(direction).normalized()*12
    look(cam,(0,0,0))
    if view in ('top','below'):
        cam.rotation_euler = (0 if view=='top' else pi,0,0)
    rot = cam.rotation_euler.to_matrix()
    graph = bpy.context.evaluated_depsgraph_get()
    points = []
    for g in fish:
        for obj in [g.body]+[val[0] for val in g.fins.values()]+g.details:
            ob = obj.evaluated_get(graph)
            transform = rot.transposed() @ ob.matrix_world.to_3x3()
            delta = rot.transposed() @ ob.matrix_world.translation
            if ob.type=='MESH':
                points.extend([transform@v.co+delta for v in ob.data.vertices])
            else:
                points.extend([transform@Vector(v)+delta for v in ob.bound_box])
    arr = np.asarray(points)
    center = (arr.max(axis=0)+arr.min(axis=0))*.5
    dx,dy,_ = arr.max(axis=0)-arr.min(axis=0)
    cam.location += rot @ Vector(center)
    aspect = 1.12 if view in ('front','back','turn','approach') else (1.24 if view=='pair' else 2.05)
    cam.data.ortho_scale = max(dx,dy*aspect)*1.12
    scene.render.resolution_x = width
    scene.render.resolution_y = round(width/aspect)


def study_pose(g):
    """Approximate the two video frames, preserving the neutral saved pose."""
    f = g.female
    bones = g.rig.pose.bones
    g.rig.rotation_euler.y = radians(9 if f else -1)
    g.rig.rotation_euler.z = radians(1 if f else -2)
    for part,deg in zip(('Chest','Belly','Stem','Tail'),(1,3,7,17) if f else (3,3,-4,-1)):
        bones['Spine.'+part].rotation_euler.z = radians(deg)
    for side,deg in zip(('L','R'),(-24,17) if f else (-10,-7)):
        bones['Fin.Pectoral.'+side].rotation_euler.y = radians(deg)
    bones['Fin.Dorsal'].rotation_euler.y = radians(-23 if f else 19)
    bones['Fin.Caudal'].rotation_euler.y = radians(8 if f else -1)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--input',type=Path,default=HERE/'guppy_mosaic.json')
    parser.add_argument('--out',type=Path,default=HERE.parents[1]/'target'/'guppy-studio')
    parser.add_argument('--draft',action='store_true')
    parser.add_argument('--pair-only',action='store_true')
    parser.add_argument('--reference',type=Path,help='Original outline for the camera overlay')
    parser.add_argument('--size',type=int,default=1440)
    args = parser.parse_args(sys.argv[sys.argv.index('--')+1:] if '--' in sys.argv else [])
    args.out = args.out.resolve()
    spec = json.loads(args.input.read_text(encoding='utf-8-sig'))
    args.out.mkdir(exist_ok=True,parents=True)
    scene = setup()
    def render(name,group,view):
        # Pose the ray fan and peduncle only for the swimming views.
        pose = group[0].rig.pose.bones
        turns = {'turn':(4,8,15),'approach':(-5,-9,8) if group[0].female else (1,-5,9)}
        for part,deg in zip(('Belly','Stem','Tail'),turns.get(view,(0,0,0))):
            pose['Spine.'+part].rotation_euler.z = radians(deg)
        if view=='swim':
            study_pose(group[0])
            view = 'turn' if group[0].female else 'approach'
        frame(scene,group,view,args.size)
        scene.render.filepath = str(args.out/(name+'.png'))
        bpy.ops.render.render(write_still=True)
    group = []
    for data in spec['fish']:
        g = Guppy(data)
        group.append(g)
        if args.pair_only:
            continue
        render(g.name+'_side',[g],'side')
        if args.draft:
            return
        for view in ('oblique','front','top','below','opposite','back','turn','approach'):
            render(g.name+'_'+view,[g],view)
        if spec.get('study_pose'):
            render(g.name+'_swim',[g],'swim')
        g.rig.rotation_euler = (0,0,0)
        for bone in g.rig.pose.bones:
            bone.rotation_euler = (0,0,0)
        g.coll.hide_render = True
    for i,g in enumerate(group):
        g.coll.hide_render = False
        g.rig.location = ((.5*g.data['tail_length']/100-.5)*g.L,0,((len(group)-1)*.5-i)*2.12)
    render('pair',group,'pair')
    if args.reference and group[0].traced:
        image = bpy.data.images.load(str(args.reference.resolve()))
        if tuple(image.size) != group[0].traced.SIZE:
            raise ValueError('Expected the original outline dimensions')
        image.pack()
        camera = scene.camera.data
        camera.show_background_images = True
        layer = camera.background_images.new()
        layer.image = image
        layer.display_depth = 'FRONT'
        layer.alpha = .33
    bpy.ops.object.select_all(action='DESELECT')
    bpy.context.view_layer.objects.active = group[0].rig
    group[0].rig.select_set(True)
    for screen in bpy.data.screens:
        for area in screen.areas:
            if area.type=='VIEW_3D':
                space = area.spaces.active
                space.overlay.show_overlays = False
                space.region_3d.view_perspective = 'CAMERA'
                space.region_3d.view_camera_zoom = 9
                space.shading.type = 'MATERIAL'
                space.shading.studio_light = 'studio.exr'
    bpy.data.texts.new('Phenotypes.json').write(json.dumps(spec,indent=2,ensure_ascii=False))
    bpy.data.texts.new('Как редактировать').write((HERE/'GuppyStudio.md').read_text(encoding='utf-8'))
    bpy.context.preferences.filepaths.save_version = 0
    bpy.ops.wm.save_as_mainfile(filepath=str(args.out/'Guppies.blend'),compress=True)


if __name__=='__main__':
    main()

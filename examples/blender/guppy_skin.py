"""Procedural UV masks for guppies. All pigments stay editable in the material."""
import bpy
import numpy as np
from math import pi
from pathlib import Path


def specimen():
    path = Path(__file__).resolve().parents[2]/'assets'/'guppy-female.png'
    image = bpy.data.images.load(str(path),check_existing=True)
    if not image.packed_file:
        image.pack()
    return image


def cornea():
    name = 'Cornea · Poecilia'
    if name in bpy.data.materials:
        return bpy.data.materials[name]
    m = solid(name,[85,80,65],.30,.19)
    b = m.node_tree.nodes.get('Principled BSDF')
    tex = m.node_tree.nodes.new('ShaderNodeTexImage')
    tex.location = -620,120
    tex.image = specimen()
    m.node_tree.links.new(tex.outputs[0],b.inputs['Base Color'])
    b.inputs['Coat Weight'].default_value = .34
    b.inputs['Coat Roughness'].default_value = .105
    b.inputs['IOR'].default_value = 1.34
    return m


def rgb(c):
    return (*[max(0,min(1,x/255))**2.2 for x in c],1)


def solid(name,c,rough,metal):
    if name in bpy.data.materials:
        return bpy.data.materials[name]
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    b = m.node_tree.nodes.get('Principled BSDF')
    m.diffuse_color = b.inputs['Base Color'].default_value = rgb(c)
    b.inputs['Roughness'].default_value = rough
    b.inputs['Metallic'].default_value = metal
    return m


def sat(v):
    return np.clip(v,0,1)


def noise(rng,u,v,w,h):
    grid = rng.uniform(-1,1,(h+2,w+2)).astype('f')
    x,y = u*w,v*h
    i,j = x.astype(int),y.astype(int)
    a,b = x-i,y-j
    a,b = a*a*(3-2*a),b*b*(3-2*b)
    return ((1-a)*grid[j,i]+a*grid[j,i+1])*(1-b)+((1-a)*grid[j+1,i]+a*grid[j+1,i+1])*b


def skin(d,name,rays=0):
    body = name=='Body'
    female = d['sex']=='female'
    main = name in ('Caudal','Dorsal')
    region = name.split('.')[0]
    params = d.get('fins',{}).get(name,{})
    opts = d.get('patterns',{}).get(name,{})
    bits = d['ornaments']
    seed = opts.get('seed',d.get('seed',38)+sum(map(ord,region)))
    rng = np.random.default_rng(seed)
    W,H = ((1280,512) if body else ((768,640) if main else (384,256)))
    v,u = np.mgrid[0:H,0:W].astype('f')
    u,v = (u+.5)/W,(v+.5)/H
    grain = rng.normal(size=(H,W)).astype('f')
    cloud = noise(rng,u,v,10,5)
    mid = noise(rng,u,v,42,19)
    speck = noise(rng,u,v,185,81)
    if body:
        base = d['body']
        secondary = d.get('body_accent') or [141,164,159]
        # Staggered rows of overlapping, arched scale margins.
        t = 2*v-1
        rows = (np.arcsin(t)*.5+.81)*10.4+u*.36+mid*.043
        y = rows%1-.5
        col = 30*u+.5*(np.floor(rows)%2)+.55*y*y+.15*cloud+.038*speck
        x = col%1
        edge = np.exp(-((x-.10)/.099)**2)
        glint = np.exp(-((x-.23)/.119)**2)*(1-2.7*y*y)
        scales = sat((.832-u)*26)*sat((u+.014)*26)*sat(v*4)
        ridge = (glint*.23-edge*.22+mid*.16)*scales+.44+.110*speck+.092*grain
        tint = sat(.50+.25*mid+.21*cloud+.18*speck+.25*glint)*scales
        tint *= sat(1.34-np.abs(t-.06)*1.8)
        shade = .81+.09*mid+.15*speck+.138*grain+scales*(.26*glint-.34*edge)
        shade -= sat((v-.59)*2.8)*.33
        shade += .13*np.exp(-((v-.58-.026*cloud)/.048)**2)
        # Gill cover, pale belly and reflected streak along the flank.
        belly = sat((.39-v+.049*cloud)*2.8)*sat((u-.17)*5)
        head = sat((u-d.get('head_start',.774)+.021*cloud+.015*mid)*12)
        # Opalescent cheek. Keep the eye socket clear of the flank pattern.
        cheek = sat(1-((u-.843+.005*mid)/.041)**2-((v-.43)/.33)**2)
        shade += (.31*speck+.26*mid+.23*grain+.2)*cheek
        arc = np.sqrt(((u-.861)/.096)**2+((t+.045)/.858)**2)
        plate = sat((.874-u)/.024)*sat((.21-t)/.25)
        if d.get('profile')=='outline':
            from guppy_outline import PROFILE
            stations,back,lower,_ = zip(*PROFILE)
            z = np.interp(u,stations,back)*v+np.interp(u,stations,lower)*(1-v)
            arc = np.sqrt(((u-.831)/.154)**2+((z+.008)/.119)**2)
            plate = sat((.84-u)/.033)*sat((.014-z)/.023)
        shadow = np.exp(-((arc-1.046)/.044)**2)*plate
        nacre = np.exp(-((arc-.918)/.067)**2)*plate
        shade *= 1-.60*shadow+.36*nacre
        ridge += .16*nacre-.19*shadow
        shade += .24*sat((u-.79)*14)*(.33+.44*speck+.18*grain)
        # Side UVs compress into narrow bands around the jaw and dorsal ridge.
        # Cross-fade to isotropic detail there, using the rest mesh coordinates.
        lateral = sat((.934-u)*25)*sat((1-v)*9)*sat(v*10)
        shade = lateral*shade+(1-lateral)*(.94-.26*sat((v-.63)*3))
        tint += head*sat(1-((u-.84)/.051)**2-((v-.49)/.29)**2)*(.6+.31*mid)
        if bits & 32:
            shade *= 1-.72*sat((.54-u+.04*cloud)*23)
        if bits & (1<<20):
            tint += .65*head
        mode = 'spots' if bits & ((1<<15)|(1<<22)|8) else 'plain'
        if bits & (1<<21):
            mode = 'bars'
        if bits & 4096:
            mode = 'lace'
        alpha = 1
    else:
        lookup = {'Caudal':'tail_color','Dorsal':'dorsal','Pectoral':'pectoral',
                  'Pelvic':'pelvic_color','Anal':'anal_color'}
        base = params.get('color') or d.get(lookup[region]) or (d['fin'] if main else [174,166,135])
        secondary = d.get('fin_accent') or [251,175,53]
        phase = u*(rays-1)+.027*mid+.013*speck
        fork = .25*sat((v-.27)*3)
        f = abs((phase+.5)%1-.5)
        veins = np.exp(-((f-fork)/.042)**2)
        thread = np.cos(phase*2*pi*7+mid*(.32+v)+grain*.32)
        ridge = .44+.19*veins+.085*np.cos(phase*2*pi)+.089*thread+.072*grain
        tint = sat(.27+.27*cloud+.15*mid+.075*speck+.18*np.cos(phase*2*pi))
        if not main:
            tint *= .13
        shade = .75+.13*mid+.09*speck+.102*grain+.16*thread+.21*veins
        shade -= .07*np.cos(pi*2*phase)
        shade += .13*noise(rng,u,v,225,19)
        shade *= .82+.18*sat(v*5)
        if main:
            shade += .14*np.sin(phase*2*pi+mid+.23*grain)*sat(v*3)
        alpha = opts.get('opacity',.87 if main else ((.48 if female else .73) if region=='Anal' else .175))
        mode = 'plain'
        if main:
            if bits & (1<<19):
                mode = 'mosaic'
            elif bits & ((1<<9)|(1<<29)|(1<<23)):
                mode = 'spots'
            elif bits & 256:
                mode = 'lace'
            elif bits & 128:
                mode = 'streaks'
    if body:
        head *= 1-.82*cheek
    mode = opts.get('mode',mode)
    density = opts.get('density',12 if body else (16 if region=='Caudal' else 9))
    size = opts.get('size',.31)
    # Work in local surface coordinates. On a fin the pattern fans out with its rays.
    if body:
        a,b = u,v*.29
    else:
        a,b = (u-.5)*(.35+v*.93),v*.80
    a = density*a+.33*mid+.10*speck+.49*cloud
    b = density*b+.24*mid-.065*speck
    pattern = np.zeros_like(u)
    if mode=='filigree':
        # Alternating branching streaks and dark transverse breaks.
        theta = u*density*pi*2
        warp = 2.45*cloud+1.12*mid+.45*speck
        field = np.sin(theta+warp+1.6*np.sin(v*17+cloud*4))
        field += .66*np.cos(2*theta+warp*2.7+v*5)
        field += 1.08*np.sin(39*v+cloud*4+mid*1.7)
        pattern = sat((field+size-.19+.19*grain)*2.22)
        tint = sat(1.13-v+.28*mid+.12*grain)
    elif mode=='mosaic':
        field = noise(rng,u,v,int(density*1.35),int(density*.77))
        field += .47*noise(rng,u,v,int(density*2.7),int(density*1.76))
        field += .20*speck+.28*cloud+.11*np.sin(phase*2*pi) if not body else .15*mid
        pattern = sat((field+size-.51+.10*grain+.14*np.sin(29*v+3*cloud+mid))*5)
        tint = sat(tint+.41*field+.19*np.sin(b))
    elif mode=='spots':
        # Independently jitter the center and radius in each cell.
        def jitter(x,y):
            return np.sin(x*13.39+y*47.73+seed)*4324.43%1
        for da in (-1,0,1):
            for db in (-1,0,1):
                i,j = np.floor(a)+da,np.floor(b)+db
                dx = a-i-.24-.52*jitter(i,j)
                dy = b-j-.24-.52*jitter(i+3,j+7)
                dist = np.hypot(dx,dy)
                pattern = np.maximum(pattern,sat((size*(.35+.91*jitter(i+9,j))-dist)*13))
    elif mode in ('bars','streaks','lace'):
        field = np.sin(3.9*a+cloud*2)+(np.cos(5*b) if mode=='lace' else 0)
        pattern = sat((size-np.abs(field))*7)
    elif mode!='plain':
        raise ValueError(f'Unsupported pattern {mode}')
    if body:
        pattern *= sat((.797-u)*24)*sat(v*5)*sat((1-v)*6)
    elif main:
        pattern *= sat(v*8)
        if bits & (1<<11):
            pattern = np.maximum(pattern,sat((v-.948+.014*mid)*80))
    m = bpy.data.materials.new(d['id']+' · '+name)
    m.diffuse_color = rgb(base)
    m.use_nodes = True
    nodes,links = m.node_tree.nodes,m.node_tree.links
    nodes.clear()
    def node(kind,label,x,y):
        n = nodes.new('ShaderNode'+kind)
        n.name = n.label = label
        n.location = x,y
        return n
    def connect(value,socket):
        if isinstance(value,bpy.types.NodeSocket):
            links.new(value,socket)
        else:
            socket.default_value = value
    def masks(label,channels,ypos):
        # Non-colour data, computed once in surface space, packed into the .blend.
        img = bpy.data.images.new(m.name+' '+label,width=W,height=H,alpha=False)
        img.colorspace_settings.name = 'Non-Color'
        pixels = np.empty((H,W,4),dtype='f')
        for i,c in enumerate(channels):
            pixels[:,:,i] = sat(c)
        pixels[:,:,3] = 1
        img.pixels.foreach_set(pixels.ravel())
        img.update()
        img.pack()
        tex = node('TexImage',label,-1250,ypos)
        tex.image,tex.extension = img,'EXTEND'
        split = node('SeparateColor',label+' · RGB',-945,ypos)
        links.new(tex.outputs[0],split.inputs[0])
        return split.outputs[:3]
    tintmap,light,relief = masks('Structure',[tint,shade*.82,ridge],350)
    pattern,extra,face = masks('Pigment',[pattern,belly if body else veins,head if body else v],-80)
    pos = -730
    def mix(label,mask,c1,c2,mode='MIX'):
        nonlocal pos
        n = node('MixRGB',label,pos,360)
        pos += 195
        n.blend_type = mode
        for s,c in zip(n.inputs,[mask,c1,c2]):
            connect(c,s)
        return n.outputs[0]
    def strength(label,socket,amount,x,y):
        n = node('Math',label,x,y)
        n.operation = 'MULTIPLY'
        links.new(socket,n.inputs[0])
        n.inputs[1].default_value = amount
        return n.outputs[0]
    pigment = mix('Основа и перелив',tintmap,rgb(base),rgb(secondary))
    if body:
        pigment = mix('Брюшко',extra,pigment,rgb(d.get('belly',[211,191,161])))
        root,_,_ = masks('Хвостовой стебель',[sat((.103-u+.021*mid+.019*speck)*10),0,0],-475)
        pigment = mix('Основание хвоста',root,pigment,rgb(d.get('peduncle') or d.get('tail_color') or d['fin']))
        pigment = mix('Голова',strength('Покрытие головы',face,d.get('head_opacity',.77),-590,-300),
                      pigment,rgb(d.get('head_color') or base))
    else:
        pigment = mix('Лучи',strength('Блеск лучей',extra,params.get('ray_mix',.19),-500,-350),pigment,rgb(params.get('ray_color',[233,210,157])))
        if region=='Caudal':
            joint,_,_ = masks('Корень',[sat((.20-v+.04*mid+.022*grain)*5),0,0],-470)
            pigment = mix('Переход к стеблю',joint,pigment,rgb(d.get('peduncle',d['body'])))
    pigment = mix('Узор',strength('Контраст',pattern,opts.get('contrast',.93),pos,-140),
                  pigment,rgb(opts.get('color',[22,24,43])))
    spots = list(opts.get('spots',[]))
    if body and d.get('flank_spot'):
        spots.append(d['flank_spot'])
    if not spots:
        spots.append(dict(center=[50,57],radii=[6,14],rgb=[22,16,24],opacity=0))
    if spots:
        uv = node('TexCoord','UV',-890,-700).outputs['UV']
        for k,spot in enumerate(spots):
            x0,y0 = spot['center']
            rx,ry = spot['radii']
            dx = pos-650
            y0 = 100-y0 if body else y0
            offset = node('VectorMath',f'Пятно {k+1} · центр',dx,-660-220*(k%2))
            offset.operation = 'SUBTRACT'
            links.new(uv,offset.inputs[0])
            offset.inputs[1].default_value = (x0/100,y0/100,0)
            radius = node('VectorMath',f'Пятно {k+1} · радиусы',dx+175,offset.location.y)
            radius.operation = 'DIVIDE'
            radius.inputs[1].default_value = (rx/100,ry/100,1)
            links.new(offset.outputs[0],radius.inputs[0])
            dist = node('VectorMath','Расстояние',dx+350,offset.location.y)
            dist.operation = 'LENGTH'
            links.new(radius.outputs[0],dist.inputs[0])
            fade = node('MapRange',f'Пятно {k+1} · видимость (To Min)',dx+530,offset.location.y)
            links.new(dist.outputs[1],fade.inputs[0])
            fade.inputs[1].default_value = spot.get('softness',.60)
            fade.inputs[2].default_value = 1.08
            fade.inputs[3].default_value = spot.get('opacity',.96)
            fade.inputs[4].default_value = 0
            pigment = mix(f'Пятно {k+1}',fade.outputs[0],pigment,rgb(spot['rgb']))
    pigment = mix('Чешуя' if body else 'Перепонка',.89,pigment,light,'MULTIPLY')
    if body:
        detail = []
        for i,key in enumerate(('Flank detail','Cheek detail')):
            uvmap = node('UVMap',key,-1220,-1060-360*i)
            uvmap.uv_map = key
            tex = node('TexImage',key+' · microstructure',-973,-1060-360*i)
            tex.image = specimen()
            links.new(uvmap.outputs[0],tex.inputs[0])
            detail.append(tex.outputs[0])
        cheekmask,_,_ = masks('Operculum',[sat((u-.77)*30)*sat((.893-u)*38)*sat(5*v)*sat(5*(1-v))*(1-shadow),0,0],-1830)
        texture = mix('Фактура покрова',cheekmask,*detail)
        luma = node('RGBToBW','Отражение',pos,-620)
        links.new(texture,luma.inputs[0])
        sheen = strength('Перламутр',luma.outputs[0],4.65,pos+175,-620)
        # Fade the lateral photo detail before the face turns toward the camera.
        flank,border,_ = masks('Flank range',[.56*lateral,1-lateral,0],-2080)
        pigment = mix('Микрорельеф',flank,pigment,sheen,'MULTIPLY')
        pigment = mix('Жаберная крышка',strength('Оттенок',cheekmask,.62,pos,-320),pigment,texture)
        relief = mix('Рельеф чешуи',.48,relief,luma.outputs[0])
        coords = node('TexCoord','Rest mesh',pos-260,-1110)
        metric = node('VectorMath','Пропорции',pos,-1110)
        metric.operation = 'MULTIPLY'
        metric.inputs[1].default_value = (1,d.get('body_width_pct',22.6 if female else 17.4)/100,
                                          d['body_depth_pct']/100)
        links.new(coords.outputs['Generated'],metric.inputs[0])
        grain3 = node('TexNoise','Пигмент головы',pos+195,-1110)
        links.new(metric.outputs[0],grain3.inputs['Vector'])
        grain3.inputs['Scale'].default_value = 81
        grain3.inputs['Detail'].default_value = 3.8
        grain3.inputs['Roughness'].default_value = .64
        relief = mix('Рельеф головы',border,relief,grain3.outputs[0])
        value = strength('Крапинки',grain3.outputs[0],1.85,pos,-490)
        lip = node('Attribute','Губы',pos,-695)
        lip.attribute_name = 'Lip'
        pigment = mix('Оттенок губ',lip.outputs['Fac'],pigment,rgb(d.get('lip_color',[166,143,109])))
        pigment = mix('Фактура головы',border,pigment,value,'MULTIPLY')
    bump = node('Bump','Рельеф',pos,-170)
    bump.inputs['Strength'].default_value = .28 if body else .18
    bump.inputs['Distance'].default_value = .006 if body else .003
    links.new(relief,bump.inputs['Height'])
    shader = node('BsdfPrincipled','Кожа' if body else 'Плавник',pos+210,350)
    links.new(pigment,shader.inputs['Base Color'])
    links.new(bump.outputs[0],shader.inputs['Normal'])
    shader.inputs['Roughness'].default_value = .44 if body else .48
    shader.inputs['Metallic'].default_value = .16 if body else .09
    shader.inputs['Coat Weight'].default_value = .015 if body else .05
    shader.inputs['IOR'].default_value = 1.38
    if not body:
        op = node('Math','Прозрачность',pos,-470)
        op.operation = 'MULTIPLY_ADD'
        op.use_clamp = True
        links.new(extra,op.inputs[0])
        op.inputs[1].default_value = .40 if main else .26
        op.inputs[2].default_value = alpha
        opacity = op.outputs[0]
        if main:
            rim,_,_ = masks('Край перепонки',[1-sat((v-.82+.05*mid+.026*grain)*6)*(.62-.43*veins),0,0],-880)
            opacity = strength('Край',opacity,1,pos,-710)
            links.new(rim,opacity.node.inputs[1])
        links.new(opacity,shader.inputs['Alpha'])
    out = node('OutputMaterial','Surface',pos+540,360)
    links.new(shader.outputs[0],out.inputs[0])
    return m


def pigment_controls(obj):
    """Expose the shader on the mesh, using only native, script-free drivers."""
    nodes = obj.active_material.node_tree.nodes

    def control(key,socket,index=None,kind='number',lo=0.,hi=1.):
        indices = range(3) if kind=='color' else (index,)
        if kind=='color':
            obj[key] = list(socket.default_value[:3])
            obj.id_properties_ui(key).update(subtype='COLOR',min=0.,max=1.)
        else:
            obj[key] = float(socket.default_value if index is None else socket.default_value[index])
            obj.id_properties_ui(key).update(min=lo,max=hi,precision=3)
        for i in indices:
            fc = socket.driver_add('default_value') if i is None else socket.driver_add('default_value',i)
            driver = fc.driver
            driver.type = 'AVERAGE'
            var = driver.variables.new()
            var.type = 'SINGLE_PROP'
            var.targets[0].id = obj
            var.targets[0].data_path = f'["{key}"]'+(f'[{i}]' if kind=='color' else '')

    for label,key,slot in [('Основа и перелив','01 Основа',1),('Основа и перелив','02 Перелив',2),
                           ('Узор','03 Рисунок',2),('Голова','05 Голова',2),('Брюшко','06 Брюшко',2),
                           ('Лучи','05 Лучи',2),('Основание хвоста','07 Стебель',2),
                           ('Переход к стеблю','07 Стебель',2)]:
        if label in nodes:
            control(key,nodes[label].inputs[slot],kind='color')
    control('04 Контраст',nodes['Контраст'].inputs[1])
    if 'Прозрачность' in nodes:
        control('06 Плотность',nodes['Прозрачность'].inputs[2])
    for k in range(1,1+len(nodes)):
        key = f'Пятно {k}'
        if key not in nodes:
            break
        control(key+' · цвет',nodes[key].inputs[2],kind='color')
        control(key+' · яркость',nodes[key+' · видимость (To Min)'].inputs[3])
        for i,axis in enumerate('UV'):
            control(key+' · '+axis,nodes[key+' · центр'].inputs[1],i)
            control(key+' · радиус '+axis,nodes[key+' · радиусы'].inputs[1],i,lo=.001)

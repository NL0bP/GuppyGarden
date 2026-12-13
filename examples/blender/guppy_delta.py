"""Anatomical landmarks measured in pixels on the second 623 x 314 drawing."""
from math import sin, pi
from mathutils import Vector

ROOT, LENGTH, AXIS = 369,347,154
SIZE = 623,314
# The lip edges extend another ~3 px beyond the last cross section.
PROFILE = [((ROOT-x)/LENGTH,(AXIS-back)/LENGTH,(AXIS-belly)/LENGTH,w/LENGTH)
    for x,back,belly,w in [
    (369,123,184,1),(353,122,181,6),(323,119,178,9),
    (292,115,178,12),(256,108,181,17),(228,106,191,22),
    (207,107,204,26),(185,112,213,29),(151,122,218,32),
    (123,130,214,32),(103,135,207,31),(81,141,200,30),
    (59,146,191,29),(39,153,181,27),(28,158,176,25),
    (22,160,172,24)]]

def image_point(x,y,offset=0):
    return Vector(((ROOT-x)/LENGTH,offset,(AXIS-y)/LENGTH))

def fins(g,contour):
    def caudal(u):
        p = image_point(361,125+56*u)
        x,y = contour([(575,9),(577,26),(573,52),(574,85),(569,118),
                       (566,154),(571,193),(568,225),(569,262),(572,298)],u)
        return p,image_point(x,y,.012*sin(pi*3*u))
    g.fan('Caudal',19,caudal,.023)
    def dorsal(u):
        x = 227+61*u
        p = image_point(x,AXIS-g.section((ROOT-x)/LENGTH)[0]*LENGTH+2)
        x,y = contour([(243,51),(260,46),(295,49),(336,49),(384,49),
                       (422,46),(419,54),(374,71),(319,93)],u)
        return p,image_point(x,y)
    g.fan('Dorsal',8,dorsal,.015)
    def anal(u):
        X = (ROOT-200-26*u)/LENGTH
        p = Vector((X,0,g.section(X)[1]+.006))
        x,y = contour([(242,209),(260,207),(296,206),(299,203),
                       (294,200),(262,198),(247,193),(237,193)],u)
        return p,p+(image_point(x,y)-p)*g.data['anal_scale_pct']/100
    g.fan('Anal',9,anal,.004)
    for s,suffix in ((-1,'.L'),(1,'.R')):
        def pectoral(u):
            x = 114+6*u+3*sin(pi*u)
            p = g.point((ROOT-x)/LENGTH,(AXIS-163-26*u)/LENGTH,s,-.001)
            x,y = contour([(166,149),(172,152),(170,161),(166,174),
                           (162,187),(151,198),(137,197),(125,192)],u)
            return p,p+(image_point(x,y,s*(.114+.029*sin(pi*u)))-p)*g.data['pectoral_scale_pct']/100
        g.fan('Pectoral'+suffix,13,pectoral,.009*s)
        def pelvic(u):
            X = (ROOT-185-18*u)/LENGTH
            p = g.point(X,g.section(X)[1]+.006,s,-.001)
            x,y = contour([(208,261),(215,250),(229,248),(229,233),(223,221)],u)
            return p,p+(image_point(x,y,s*.056)-p)*g.data['pelvic_scale_pct']/100
        g.fan('Pelvic'+suffix,5,pelvic,.006*s)

"""Profile stations measured on the supplied 992 x 521 side view.
Image x grows toward the tail. Model x grows toward the mouth.
Widths are estimates from the front views, independent of the side trace.
"""
from math import sin, pi
from mathutils import Vector

LENGTH = 520
SIZE = 992,521
ROOT = 568
AXIS = 268
# Photo column, back, belly, half breadth in pixels.
PROFILE = [((ROOT-x)/LENGTH,(AXIS-back)/LENGTH,(AXIS-belly)/LENGTH,w/LENGTH)
    for x,back,belly,w in [
    (568,199,331,1),(546,197,338,11),(520,195,341,15),
    (465,190,337,20),(425,187,335,25),(399,186,343,31),
    (370,186,359,38),(343,186,374,45),(320,189,382,51),
    (273,196,388,56),(225,206,380,58),(187,218,365,56),
    (145,229,345,52),(120,232,335,49),(96,235,323,47),
    (77,242,306,45),(63,246,287,42),(54,248,275,40),
    (48,254,271,39)]]

def image_point(x,y,offset=0):
    return Vector(((ROOT-x)/LENGTH,offset,(AXIS-y)/LENGTH))

def fins(g, contour):
    def caudal(u):
        p = image_point(545,201+133*u)
        x,y = contour([(803,25),(824,32),(838,48),(858,64),(870,91),
                       (870,111),(886,145),(885,186),(895,214),(884,243),
                       (903,269),(904,304),(890,338),(874,367),(875,397),
                       (860,429),(842,458),(844,487),(829,511),(801,514),
                       (757,510)],u)
        return p,image_point(x,y,.012*sin(4*u))
    g.fan('Caudal',19,caudal,.037)
    def dorsal(u):
        x = 321+145*u
        p = image_point(x,AXIS-g.section((ROOT-x)/LENGTH)[0]*LENGTH+3)
        x,y = contour([(429,87),(465,77),(493,79),(529,82),(560,84),
                       (593,87),(623,94),(646,102),(595,156),(545,197)],u)
        return p,image_point(x,y)
    g.fan('Dorsal',8,dorsal,.023)
    def anal(u):
        # A single anal bundle trails above the two folded pelvic fans.
        # The last rays extend past the membrane, as on the male photo.
        x = 349+26*u
        p = image_point(x,AXIS-g.section((ROOT-x)/LENGTH)[1]*LENGTH-3)
        x,y = contour([(415,377),(443,372),(478,371),(485,368),
                       (483,364),(454,364),(450,357),(439,355),(417,357)],u)
        return p,p+(image_point(x,y)-p)*g.data['anal_scale_pct']/100
    g.fan('Anal',9,anal,.005)
    for s,suffix in ((-1,'.L'),(1,'.R')):
        def pectoral(u):
            x = 228+12*u+4*sin(pi*u)
            p = g.point((ROOT-x)/LENGTH,(AXIS-289-49*u)/LENGTH,s,-.001)
            x,y = contour([(321,229),(339,236),(355,251),(365,271),
                           (372,305),(365,319),(343,338),(328,357),
                           (298,371)],u)
            return p,p+(image_point(x,y,s*(.145+.035*sin(pi*u)))-p)*g.data['pectoral_scale_pct']/100
        g.fan('Pectoral'+suffix,13,pectoral,.012*s)
        def pelvic(u):
            x = 312+31*u
            X = (ROOT-x)/LENGTH
            p = g.point(X,g.section(X)[1]+.010,s,-.001)
            x,y = contour([(344,397),(373,401),(397,396),(416,384),(399,379)],u)
            return p,p+(image_point(x,y,s*.061)-p)*g.data['pelvic_scale_pct']/100
        g.fan('Pelvic'+suffix,5,pelvic,.006*s)

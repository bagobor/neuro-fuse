"""Generate Ada and the memory tank with blender -b --factory-startup -P echo.py."""

import math
import random
import sys
from pathlib import Path

import bpy

ART = Path(__file__).resolve().parent
sys.path.insert(0, str(ART))
sys.dont_write_bytecode = True
from ice import BLACK, STEEL, X, Y, Z, Part, collection, export, finish, materials, scene

CYAN = finish("Echo / Phosphor", (.03, .6, .8), .12, .31, ((.015, .89, 1), 3.7))
WHITE = finish("Echo / Iris", (.78, .98, 1), .1, .24, ((.26, .98, 1), 10.))
PEARL = finish("Echo / China", (.79, .89, .91), .15, .38, ((.56, .89, 1), .2))
GLAZE = finish("Echo / Lips", (.241, .289, .374), .16, .48, ((.12, .31, .39), .119))
INK = finish("Echo / Crack", (.005, .022, .043), .31, .51)
SILK = finish("Echo / Silk", (.363, .532, .556), .23, .56, ((.25, .783, 1), .139))
SHADOW = finish("Echo / Velvet", (.038, .116, .163), .36, .4, ((.003, .55, .71), .104))
FROST = finish("Echo / Fibre", (.179, .59, .63), .32, .27, ((.034, .777, 1), .72))
SHELL = finish("Bay / Enamel", (.47, .54, .6), .47, .33)
POD = finish("Bay / Bath", (.015, .129, .154), .26, .35, ((.004, .51, .68), .844))
CABLE = finish("Bay / Rubber", (.008, .015, .026), .22, .58)
AMBER = finish("Bay / Marker", (.93, .341, .002), .23, .32, ((1, .149, .008), 2.81))
GLASS = finish("Bay / Glass", (.013, .48, .611), .04, .16, ((0, .44, .54), .45))
glass = materials[GLASS]
glass.surface_render_method = 'BLENDED'
glass.node_tree.nodes.get("Principled BSDF").inputs["Alpha"].default_value = .168
rng = random.Random(75)
sin, cos, tau = math.sin, math.cos, math.tau


# Each row describes the width, brow or cheek depth and back of the head.
PROFILE = [
    (1.606, .029, -.159, -.089), (1.617, .054, -.174, -.05),
    (1.639, .076, -.181, -.014), (1.652, .086, -.184, .008),
    (1.677, .096, -.179, .034), (1.705, .109, -.179, .049),
    (1.725, .11, -.168, .058), (1.749, .111, -.163, .061),
    (1.771, .113, -.176, .067), (1.805, .115, -.172, .072),
    (1.848, .103, -.163, .055), (1.876, .082, -.144, .032),
    (1.898, .048, -.106, .007), (1.905, .019, -.077, -.021)
]


def front(x, z):
    for (a, w, f, b), (h, w2, f2, b2) in zip(PROFILE, PROFILE[1:]):
        if z <= h:
            t = (z-a)/(h-a)
            radius = w + t*(w2-w)
            depth = f + t*(f2-f)
            mid = (b + t*(b2-b) + depth)/2
            return mid + (depth-mid)*math.sqrt(max(0., 1 - (x/radius)**2))
    raise ValueError("Outside face")


def fracture(p, mat, points, w, offset=.002):
    path = []
    for (x, z), (u, h) in zip(points, points[1:]):
        for i in range(4):
            a = x + (u-x)*i*.25
            b = z + (h-z)*i*.25
            path.append((a, front(a,b)-offset, b, w*(1-.04*i)))
    path.append((u, front(u,h)-offset, h, w*.09))
    p.sweep(mat, path, 4)


def head(group):
    p = Part("EchoHead", (0, -.021, 1.649))
    sections = []
    for z, w, f, b in PROFILE:
        ring = p.verts([(math.sin(tau*i/32)*w, (b+f)/2-(b-f)/2*cos(tau*i/32), z)
                        for i in range(32)])
        if sections:
            p.connect(sections[-1], ring, PEARL)
        else:
            p.face(ring[::-1], PEARL)
        sections.append(ring)
    p.face(ring, PEARL)
    p.sweep(PEARL, [(0, -.174, 1.681, .014, .012), (0, -.183, 1.69, .019, .019),
                    (0, -.18, 1.697, .015, .026), (0, -.167, 1.73, .011, .018),
                    (0, -.156, 1.761, .016, .021)], 8)
    for s in (1, -1):
        p.mirror = s
        p.sweep(PEARL, [(.013, -.175, 1.681, .007), (.016, -.18, 1.688, .009),
                        (.014, -.17, 1.696, .005)], 6)
        p.sweep(GLAZE, [(.009, -.189, 1.684, .001), (.017, -.188, 1.684, .003),
                        (.021, -.186, 1.686, .001)], 5)
        p.scale(INK, [(.014, -.171, 1.736), (.025, -.169, 1.749),
                      (.047, -.164, 1.754), (.074, -.147, 1.75), (.091, -.126, 1.747),
                      (.069, -.154, 1.722), (.036, -.169, 1.721)], .006, .02,
                (.049, -.172, 1.737))
        p.scale(WHITE, [(.023, -.175, 1.735), (.039, -.176, 1.741),
                        (.06, -.168, 1.742), (.078, -.15, 1.739), (.059, -.169, 1.73),
                        (.041, -.176, 1.729)], .002, .006, (.05, -.177, 1.736))
        p.sweep(GLAZE, [(.019, -.178, 1.77, .002), (.041, -.171, 1.774, .004),
                        (.067, -.156, 1.773, .004), (.091, -.133, 1.762, .0005)], 5)
        p.scale(GLAZE, [(0, -.188, 1.66), (.009, -.188, 1.663), (.032, -.178, 1.651),
                        (.009, -.188, 1.654), (0, -.188, 1.652)], .004, .009)
        p.sweep(INK, [(0, -.192, 1.652, .0015), (.014, -.19, 1.652, .0013),
                      (.031, -.18, 1.65, .0003)], 4)
        p.scale(GLAZE, [(0, -.191, 1.65), (.029, -.181, 1.65), (.012, -.188, 1.644),
                        (0, -.187, 1.643)], .004, .009)
        fracture(p, INK, [(.057, 1.727), (.049, 1.711), (.051, 1.689),
                          (.045, 1.671), (.046, 1.654)], .0019)
        fracture(p, CYAN, [(.057, 1.726), (.051, 1.712), (.052, 1.691)], .00078, .004)
        p.sweep(SILK, [(.088, -.068, 1.796, .027), (.119, -.055, 1.703, .029),
                       (.109, -.103, 1.601, .02), (.141, -.126, 1.517, .004)], 7)
        p.sweep(STEEL, [(.101, -.072, 1.743, .017), (.119, -.107, 1.706, .013), (.12, -.112, 1.641, .009),
                        (.104, -.135, 1.566, .0002)], 5)
        p.sweep(CYAN, [(.119, -.124, 1.678, .002), (.117, -.126, 1.638, .002),
                       (.107, -.138, 1.591, .0003)], 5)
    p.mirror = 1
    fracture(p, INK, [(-.031, 1.865), (-.017, 1.831), (-.038, 1.807),
                      (-.033, 1.789), (-.061, 1.748)], .0021)
    fracture(p, INK, [(-.038, 1.807), (-.062, 1.811), (-.072, 1.796),
                      (-.093, 1.793)], .0013)
    fracture(p, INK, [(.093, 1.728), (.069, 1.706), (.053, 1.699),
                      (.064, 1.68), (.047, 1.662), (.038, 1.632)], .0018)
    fracture(p, INK, [(-.014, 1.612), (-.009, 1.632), (-.028, 1.646),
                      (-.037, 1.639), (-.055, 1.647)], .0014)
    # Frame the face with a hood of pale folded glass.
    for s in (1, -1):
        p.mirror = s
        p.sweep(SHADOW, [(0, -.051, 1.906, .057, .104),
                         (.071, -.032, 1.877, .07, .138), (.123, .014, 1.783, .057, .144),
                         (.126, .057, 1.635, .062, .157), (.15, .102, 1.524, .071, .121)], 8)
        p.sweep(SILK, [(0, -.103, 1.907, .049, .078),
                       (.076, -.111, 1.882, .049, .089), (.131, -.072, 1.804, .042, .071),
                       (.141, -.056, 1.685, .025, .063), (.172, -.067, 1.568, .016, .049),
                       (.149, -.098, 1.429, .002)], 7)
        p.sweep(FROST, [(0, -.189, 1.899, .001), (.071, -.193, 1.875, .005),
                        (.127, -.148, 1.806, .003), (.143, -.121, 1.677, .002),
                        (.167, -.116, 1.583, .0007)], 5)
    p.build(group)


def halo(group):
    p = Part("EchoHalo", (0, .13, 1.746))
    for j, (r, n, length, width, mat) in enumerate([
        (.27, 5, .96, .0041, CYAN), (.296, 12, .71, .0017, FROST),
        (.312, 6, .31, .0021, CYAN)]):
        for i in range(n):
            path = []
            for k in range(26):
                t = tau * (i+k*length/25)/n + j*.11
                path.append((r*sin(t), .13+.037*cos(t*j), 1.746+r*cos(t), width))
            p.sweep(mat, path, 4, Y)
    for i in range(60):
        t = tau * i/60
        r = .346 if i%5==0 else .305
        p.sweep(CYAN if i%5==0 else FROST,
                [(.28*sin(t), .128, 1.746+.28*cos(t), .0021),
                 (r*sin(t), .128, 1.746+r*cos(t), .0006)], 4)
    p.build(group)


def hand(p, reach):
    if reach:
        p.sweep(PEARL, [(.296, -.383, 1.331, .032), (.286, -.455, 1.333, .046, .022),
                        (.284, -.481, 1.344, .041, .02)], 8)
        for i in range(4):
            x = .25+.022*i
            d = .008*(i-1.5)
            h = .091-.016*abs(i-1)
            p.sweep(PEARL, [(x, -.476, 1.339, .011), (x+d, -.51, 1.364, .009),
                            (x+d, -.533, 1.333+h*.78, .007),
                            (x+d-.008, -.528, 1.337+h, .004)], 6)
        p.sweep(PEARL, [(.261, -.43, 1.341, .018), (.222, -.447, 1.377, .011),
                        (.217, -.481, 1.396, .005)], 7)
    else:
        p.sweep(PEARL, [(.123, -.179, 1.266, .032), (.08, -.191, 1.333, .047, .021),
                        (.061, -.183, 1.351, .041, .018)], 7)
        for i in range(4):
            x, z = .034+.018*i, 1.326+.015*i
            p.sweep(PEARL, [(x, -.193, z, .012), (x-.028, -.199, z+.027, .01),
                            (x-.048, -.191, z+.05, .007),
                            (x-.065+.007*abs(i-1), -.172, z+.06, .004)], 6)
        p.sweep(PEARL, [(.117, -.188, 1.31, .017), (.123, -.17, 1.361, .011),
                        (.106, -.161, 1.392, .006)], 6)


def apparition(group):
    p = Part("EchoBody")
    p.sweep(SHADOW, [(0, .096, .419, .122), (0, .034, .592, .17, .124),
                     (0, .01, .963, .188, .132), (0, .013, 1.182, .127, .107),
                     (0, .006, 1.354, .179, .149), (0, .018, 1.472, .214, .103),
                     (0, .034, 1.55, .093)], 13)
    p.sweep(PEARL, [(0, 0, 1.456, .085), (0, -.012, 1.58, .058),
                    (0, -.045, 1.68, .072)], 9)
    for s in (1, -1):
        p.mirror = s
        p.sweep(PEARL, [(.123, .056, 1.484, .056), (.221, .016, 1.447, .072),
                        (.271, -.035, 1.338, .055), (.289, -.073, 1.198, .052)], 8)
        p.sweep(SILK, [(.291, -.067, 1.219, .062), (.295, -.147, 1.224, .067),
                       (.302, -.303, 1.296, .041), (.296, -.4, 1.339, .033)] if s>0 else
                [(.288, -.061, 1.228, .062), (.264, -.124, 1.175, .06),
                 (.188, -.181, 1.216, .044), (.122, -.182, 1.274, .033)], 8)
        hand(p, s>0)
        p.sweep(SILK, [(.042, .077, 1.541, .081, .13), (.186, .015, 1.492, .089, .142),
                       (.272, -.007, 1.422, .075, .117), (.309, .01, 1.314, .06, .094),
                       (.347, .031, 1.141, .032, .057), (.374, .069, .843, .002)], 7, Z)
        p.scale(SILK, [(.016, -.18, 1.402), (.086, -.124, 1.557), (.223, -.08, 1.516),
                       (.171, -.109, 1.312), (.054, -.132, 1.094)], .042, .14)
        p.sweep(FROST, [(.064, -.031, 1.548, .008), (.14, -.135, 1.486, .013),
                        (.146, -.167, 1.366, .007), (.089, -.135, 1.143, .003)], 6)
        p.sweep(CYAN, [(.042, -.14, 1.49, .003), (.096, -.149, 1.535, .004),
                       (.215, -.118, 1.472, .003), (.293, -.119, 1.384, .002),
                       (.341, -.058, 1.17, .0008)], 5)
        for i in range(4):
            x = .213 + .032*i
            p.sweep(SHADOW if i%2 else SILK,
                    [(x, .037, 1.354, .049), (x+.031, .087, 1.136, .044),
                     (x-.009, .161, .91, .033), (x+.085, .176, .641, .017),
                     (x+.05, .14, .389+.069*i, .001)], 5)
    p.mirror = 1
    p.scale(CYAN, [(0, -.136, 1.548), (.032, -.167, 1.474),
                   (0, -.178, 1.41), (-.032, -.167, 1.474)], .014, .047)
    for i in range(26):
        t = tau*i/26
        r = rng.uniform(-.023,.029)
        edge = rng.uniform(.023, .53)
        phi = t + .44*sin(3*t)
        path = [(.148*sin(t), -.137*cos(t), 1.28+.053*cos(2*t), .049, .024),
                (.162*sin(t), -.143*cos(t), 1.09, .054, .026),
                (.208*sin(t), .021-.161*cos(t), .921, .059, .035),
                (.239*sin(t+.1), .042-.178*cos(t+.1), .688, .057, .029),
                ((.267+r)*sin(t+.17), .074-.195*cos(t+.17), .566, .049, .021),
                ((.291+r)*sin(phi), .126-.209*cos(phi), edge+.053, .013, .008),
                ((.297+r)*sin(phi+.056), .158-.193*cos(phi+.056), edge, .001)]
        axis = X*cos(t) + Y*sin(t)
        p.sweep([SHADOW, SILK, SILK, SHADOW, SILK, PEARL][i%6], path, 5, axis)
        if i%4 == 0:
            p.sweep(FROST, [(x+.026*sin(t), y-.028*cos(t), z, .003)
                            for x,y,z,*_ in path[:-1]], 4)
    for i in range(54):
        t = rng.uniform(0, tau)
        x,y = .361*sin(t), .132-.256*cos(t)
        z = rng.uniform(.013, .857)
        p.sweep(CYAN if i%4 == 0 else FROST, [(x, y, z, .0016),
                (x, y, z+rng.uniform(.007,.124), .0027)], 4)
    p.build(group)


def occupant(p):
    p.sweep(CABLE, [(0, .103, 1.347, .096), (0, .091, 1.457, .211, .147),
                    (0, .085, 1.672, .148, .127), (0, .048, 1.942, .212, .166),
                    (0, .059, 2.064, .252, .154), (0, .067, 2.158, .119)], 10)
    p.sweep(BLACK, [(0, .051, 2.119, .074), (0, .027, 2.236, .068),
                    (0, .039, 2.319, .103)], 8)
    p.sweep(CABLE, [(0, -.067, 2.207, .058, .067), (0, -.008, 2.256, .117, .131),
                    (0, .047, 2.372, .146, .159), (0, .087, 2.475, .107, .126),
                    (0, .077, 2.502, .058, .074)], 10)
    p.sweep(STEEL, [(0, -.052, 2.26, .113, .074), (0, -.114, 2.249, .094, .063),
                    (0, -.174, 2.221, .058, .047)], 8)
    p.sweep(CABLE, [(0, -.16, 2.227, .041), (0, -.213, 2.214, .044),
                    (-.097, -.262, 2.091, .037), (-.228, -.318, 1.977, .041),
                    (-.447, -.238, 1.93, .043), (-.586, -.197, 2.16, .061)], 7)
    p.sweep(CYAN, [(0, -.193, 2.221, .046), (0, -.213, 2.208, .045)], 8)
    for s in (1, -1):
        p.mirror = s
        p.sweep(CABLE, [(.158, .038, 2.065, .099), (.246, .047, 2.03, .108),
                        (.281, .022, 1.877, .078), (.334, -.033, 1.691, .054),
                        (.345, -.106, 1.582, .067), (.367, -.154, 1.398, .034),
                        (.374, -.16, 1.303, .054, .032)], 8)
        for i in range(4):
            x = .341+.021*i
            p.sweep(CABLE, [(x, -.167, 1.336, .014), (x+.006, -.163, 1.267, .011),
                            (x-.021, -.181, 1.21+.011*i, .006)], 5)
        p.sweep(CABLE, [(.094, .077, 1.469, .111), (.123, .046, 1.327, .12),
                        (.126, -.043, 1.052, .078), (.133, .006, .918, .093),
                        (.125, .099, .654, .042), (.125, .063, .568, .057),
                        (.131, -.069, .507, .06, .036)], 9)
        p.sweep(STEEL, [(.122, .017, 1.019, .093), (.128, .012, .966, .104)], 8)
        p.sweep(STEEL, [(.331, -.061, 1.663, .071), (.339, -.092, 1.598, .082)], 8)
        p.sweep(FROST, [(.33, -.067, 1.658, .074), (.336, -.074, 1.648, .079)], 8)
        for i in range(3):
            d = i*.067
            p.sweep(BLACK if i!=1 else SHADOW, [(.085, .054, 2.38, .025),
                    (.129+d, .099, 2.491, .027), (.209+d, .114, 2.605, .025),
                    (.178+d, .068, 2.827, .029), (.156+d, .081, 3.049, .035)], 7)
        p.sweep(STEEL, [(.144, .039, 1.611, .028), (.313, .093, 1.509, .033),
                        (.471, .071, 1.46, .047), (.609, .035, 1.191, .053)], 7)
        p.sweep(CABLE, [(.126, .062, .739, .023), (.261, .043, .682, .026),
                        (.381, .139, .549, .024), (.405, .139, .283, .025)], 7)
    p.mirror = 1


def tank(group):
    p = Part("MemoryBay")
    # Closed octagonal base and rails.
    for h, sign in [(0, 1), (3.4, -1)]:
        def level(a):
            return h+sign*a
        for mat, a, b, w, d in [(BLACK, 0, .131, .906, .821), (STEEL, .112, .18, .881, .801),
                                (BLACK, .18, .351, .834, .757), (CYAN, .338, .365, .731, .699),
                                (STEEL, .361, .402, .717, .697)]:
            p.sweep(mat, [(0,0, level(a),w,d), (0,0,level(b),w,d)], 12, X, tau/24)
        p.scale(SHELL, [(-.536, -.69, level(.169)), (-.332, -.782, level(.093)),
                        (.332, -.782, level(.093)), (.536, -.69, level(.169)),
                        (.329, -.751, level(.315)), (-.329, -.751, level(.315))],
                .026, .201, (0, -.801, level(.241)))
        p.scale(BLACK, [(-.189, -.813, level(.146)), (.189, -.813, level(.146)),
                        (.151, -.814, level(.278)), (-.151, -.814, level(.278))], .01, .056)
        for i in range(5):
            x = -.129+.06*i
            p.sweep(AMBER if i==0 else FROST,
                    [(x, -.833, level(.19), .012), (x+.021, -.833, level(.243), .012)], 4)
    p.sweep(BLACK, [(0, .489, .286, .714, .272), (0, .489, 3.116, .714, .272)], 10)
    p.sweep(POD, [(0, .319, .313, .651, .166), (0, .319, 3.113, .651, .166)], 10)
    for i in range(15):
        z = .488 + i*.172
        p.sweep(FROST, [(-.51, .133, z, .005), (.51, .133, z, .005)], 4)
    for s in (1, -1):
        p.mirror = s
        p.sweep(BLACK, [(.628, .04, .194, .19,.432), (.712, .021, .851, .147,.368),
                        (.702, .03, 2.619, .154,.365), (.637, .04, 3.187, .174,.419)], 8)
        p.sweep(STEEL, [(.578, -.228, .264, .093), (.649, -.239, .887, .079),
                        (.651, -.232, 2.521, .07), (.591, -.208, 3.16, .079)], 8)
        p.sweep(CYAN, [(.504, -.171, .337, .024), (.567, -.211, .811, .021),
                       (.567, -.211, 2.553, .021), (.509, -.169, 3.076, .024)], 6)
        p.sweep(SHELL, [(.534, -.431, .246, .08), (.597, -.336, .817, .049),
                        (.596, -.336, 2.583, .049), (.527, -.436, 3.162, .08)], 6)
        for i in range(2):
            x = .803 + .057*i
            p.sweep(CABLE, [(.509, .031, .047, .061), (x, .163, .347, .061),
                    (x+.014, .188, .886, .047), (x-.028, .319, 1.366, .053),
                    (x-.11, .511, 1.968, .053), (x-.051, .432, 2.793, .069),
                    (.489, .269, 3.309, .067)], 7)
        for i in range(4):
            z = .496+.653*i
            p.scale(SHELL, [(.681, -.351, z), (.81, -.226, z+.047),
                            (.851, -.217, z+.531), (.672, -.356, z+.607)], .053, .336)
            p.sweep(BLACK, [(.714, -.387, z+.143, .024), (.729, -.393, z+.514, .027)], 5)
            p.sweep(AMBER, [(.711, -.419, z+.172, .011), (.72, -.421, z+.296, .011)], 5)
    p.mirror = 1
    occupant(p)
    for _ in range(78):
        x = rng.uniform(-.477,.477)
        z = rng.uniform(.403,2.961)
        y = rng.uniform(-.31,.15)
        w = rng.uniform(.0018,.007)
        p.sweep(FROST, [(x,y,z,w), (x,y,z+3*w,w*.48)], 4)
    p.build(group)
    p = Part("BayGlass")
    # A front-only curved surface keeps the suspended body readable through one layer.
    lower, upper = [], []
    for i in range(19):
        t = (i/18-.5)*math.pi*.882
        lower.append((.612*sin(t), -.127-.542*cos(t), .359))
        upper.append((.612*sin(t), -.127-.542*cos(t), 3.041))
    a,b = p.verts(lower),p.verts(upper)
    for i in range(18):
        p.face((a[i],a[i+1],b[i+1],b[i]), GLASS)
    for t in (-.843, .911):
        x,y = .615*sin(t), -.128-.545*cos(t)
        p.sweep(FROST, [(x,y,.434,.004), (x,y,2.963,.004)], 4)
        for i in range(24):
            z = .548+.098*i
            p.sweep(FROST, [(x,y,z,.003), (x-.027,y+x*.048,z,.002)], 4)
    p.build(group)


def preview(path):
    def point_at(ob, target=(0, 0, 1.6)):
        from mathutils import Vector
        ob.rotation_euler = (Vector(target)-ob.location).to_track_quat('-Z', 'Y').to_euler()

    def light(name, xyz, rgb, power, size):
        data = bpy.data.lights.new(name, 'AREA')
        data.energy, data.color, data.shape, data.size = power, rgb, 'DISK', size
        ob = bpy.data.objects.new(name, data)
        scene.collection.objects.link(ob)
        ob.location = xyz
        point_at(ob)

    scene.world = bpy.data.worlds.new("Memories")
    scene.world.node_tree.nodes.get("Background").inputs["Color"].default_value = (.008, .012, .022, 1)
    scene.render.engine = 'CYCLES'
    scene.cycles.samples = 8
    scene.cycles.use_denoising = True
    scene.render.resolution_x = 1200
    scene.render.resolution_y = 1220
    scene.render.resolution_percentage = 100
    scene.render.image_settings.file_format = 'PNG'
    scene.render.filepath = path
    light("Key", (-2, -4, 6), (.74, .84, 1), 231, 3)
    light("Ice", (-1, 1.2, 1.8), (.05, .85, 1), 128, 2)
    light("Fire", (3, 1, 2), (1, .095, .08), 78, 1.5)
    camera = bpy.data.cameras.new("Shot")
    camera.lens = 54
    camera.clip_start = .01
    scene.camera = bpy.data.objects.new("Shot", camera)
    scene.collection.objects.link(scene.camera)
    scene.camera.location = (.31, -5.9, 1.61)
    point_at(scene.camera, (.931, 0, 1.691))
    bpy.ops.render.render(write_still=True)
    scene.render.filepath = str(Path(path).with_name("portrait.png"))
    scene.render.resolution_x = 860
    scene.render.resolution_y = 1040
    scene.camera.location = (.089, -1.22, 1.71)
    point_at(scene.camera, (0, -.09, 1.687))
    bpy.ops.render.render(write_still=True)


ada = collection("Ada")
head(ada)
halo(ada)
apparition(ada)
export(ada, "echo")
bay = collection("Memory tank")
tank(bay)
export(bay, "bay")
for obj in bay.objects:
    obj.location.x += 1.88
for area in bpy.context.screen.areas:
    if area.type == 'VIEW_3D':
        space = area.spaces.active
        space.region_3d.view_location = (.992, 0, 1.699)
        space.region_3d.view_distance = 5.34
        space.region_3d.view_rotation = (.7071068, .7071068, 0, 0)
        space.shading.color_type = 'MATERIAL'
        space.overlay.show_overlays = False
bpy.ops.wm.save_as_mainfile(filepath=str(ART / "echo.blend"), compress=True)
if "--" in sys.argv:
    preview(sys.argv[sys.argv.index("--") + 1])

"""Figures, bodies, regions, curves, places on the earth."""
import math
import sympy as sp
from sympy import Rational as Q, sqrt, pi, acos
from make import *

r = sp.Symbol('r', positive=True)
topic('in the plane')
exact('Area[Polygon[{{0, 0}, {5, 0}, {6, 3}, {1, 4}}]]', 18, 'python'); P = [(0, 0), (5, 0), (6, 3), (1, 4)]; assert sum(P[i][0]*P[(i + 1) % 4][1] - P[(i + 1) % 4][0]*P[i][1] for i in range(4)) == 36
exact('Area[Disk[{0, 0}, r]]', pi*r**2, 'law')
exact('Area[Ellipsoid[{0, 0}, {3, 5}]]', 15*pi, 'law')
exact('Perimeter[Triangle[{{0, 0}, {5, 0}, {0, 12}}]]', 30, 'hand')
exact('ArcLength[Circle[{1, 2}, 7]]', 14*pi, 'law')
exact('EuclideanDistance[{1, -2, 3}, {4, 2, 3}]', 5, 'hand')
exact('RegionCentroid[Triangle[{{0, 0}, {6, 0}, {3, 9}}]]', [3, 3], 'law')
exact('Area[RegionUnion[Rectangle[{0, 0}, {4, 2}], Rectangle[{3, 1}, {6, 5}]]]', 19, 'hand')
lens = 2*pi/3*4 - 2*sqrt(3); assert abs(sp.N(lens - (2*4*acos(Q(1, 2)) - 1*sqrt(16 - 4)))) < 1e-12
exact('Area[RegionIntersection[Disk[{0, 0}, 2], Disk[{2, 0}, 2]]]', lens)
exact('Area[RegionDifference[Rectangle[{0, 0}, {6, 6}], Disk[{3, 3}, 2]]]', 36 - 4*pi, 'hand')
exact('Area[ImplicitRegion[x^2/9 + y^2/4 <= 1, {x, y}]]', 6*pi, 'law')
exact('RegionDistance[Rectangle[{0, 0}, {2, 1}], {5, 5}]', 5, 'hand')
t('RegionIntersection[Line[{{0, 0}, {4, 4}}], Circle[{0, 0}, 1]]', 'says Sqrt[2]/2 || 1/Sqrt[2] || 0.7071')
t('RegionMember[Polygon[{{0, 0}, {4, 0}, {2, 5}}], {2, 3}]', 'value True')
t('Sort[ConvexHullMesh[{{0, 0}, {4, 0}, {2, 1}, {4, 3}, {0, 3}}] // MeshCoordinates]', 'close {{0, 0}, {0, 3}, {4, 0}, {4, 3}}')
exact('Area[ConvexHullRegion[{{0, 0}, {4, 0}, {2, 1}, {4, 3}, {0, 3}}]]', 12, 'hand')
close('Area[DiscretizeRegion[Disk[]]]', mp.pi, tol='1e-2')
says('triangle with sides 7, 8 and 9', f'{math.degrees(math.acos((64 + 81 - 49)/144)):.2f} & 26.83', 'python'); assert abs(math.sqrt(12*5*4*3) - 26.83) < .005
says('hypotenuse of a right triangle with legs 20 and 21', '29')
says('area of a regular hexagon with side 4', '41.57 || 24 Sqrt[3]')
says('angle sum of a 9-gon', '1260')
says('circle through (0,0), (6,0) and (0,8)', '5 & 3, 4 || (x - 3)^2 + (y - 4)^2 = 25 || radius 5')
says('distance from the point (3, 4) to the line 3x + 4y = 5', '4')
says('construct a triangle with sides 5, 6, 7', 'picture')
topic('in space')
exact('Volume[Ball[{0, 0, 0}, r]]', 4*pi*r**3/3, 'law')
exact('Volume[Cylinder[{{0, 0, 0}, {0, 0, 6}}, 2]]', 24*pi, 'law')
exact('Volume[Cone[{{0, 0, 0}, {0, 0, 9}}, 2]]', 12*pi, 'law')
exact('Volume[Tetrahedron[{{0, 0, 0}, {3, 0, 0}, {0, 4, 0}, {0, 0, 5}}]]', 10, 'hand')
exact('SurfaceArea[Cuboid[{0, 0, 0}, {2, 3, 4}]]', 52, 'hand')
exact('Volume[Ellipsoid[{0, 0, 0}, {1, 2, 3}]]', 8*pi, 'law')
exact('Volume[RegionIntersection[Ball[{0, 0, 0}, 2], Ball[{2, 0, 0}, 2]]]', sp.simplify(2*pi*1**2*(3*2 - 1)/3), 'law')
close('PolyhedronData["Icosahedron", "Volume"] // N', 5*(3 + mp.sqrt(5))/12, 'law')
says('volume of a torus with radii 5 and 2', '394.8 || 40 Pi^2 || 40 π^2')
says('how many faces, edges and corners has a truncated cube', '14 & 36 & 24', 'law')
says('angle between the diagonals of a cube', '70.53', 'python'); assert abs(math.degrees(math.acos(1/3)) - 70.53) < .01
topic('on the earth')


def vincenty(p, q):
    """Distance on WGS84 in km, by Vincenty's inverse method."""
    A, fl = 6378137.0, 1/298.257223563
    B = A*(1 - fl)
    u1, u2 = (math.atan((1 - fl)*math.tan(math.radians(v[0]))) for v in (p, q))
    L = l = math.radians(q[1] - p[1])
    for _ in range(200):
        ss = math.hypot(math.cos(u2)*math.sin(l), math.cos(u1)*math.sin(u2) - math.sin(u1)*math.cos(u2)*math.cos(l))
        cs = math.sin(u1)*math.sin(u2) + math.cos(u1)*math.cos(u2)*math.cos(l)
        sg = math.atan2(ss, cs); sa = math.cos(u1)*math.cos(u2)*math.sin(l)/ss; c2 = 1 - sa*sa
        cm = cs - 2*math.sin(u1)*math.sin(u2)/c2; C = fl/16*c2*(4 + fl*(4 - 3*c2))
        l = L + (1 - C)*fl*sa*(sg + C*ss*(cm + C*cs*(2*cm*cm - 1)))
    us = c2*(A*A - B*B)/B/B
    AA = 1 + us/16384*(4096 + us*(-768 + us*(320 - 175*us))); BB = us/1024*(256 + us*(-128 + us*(74 - 47*us)))
    ds = BB*ss*(cm + BB/4*(cs*(2*cm*cm - 1) - BB/6*cm*(4*ss*ss - 3)*(4*cm*cm - 3)))
    return B*AA*(sg - ds)/1000


says('GeoDistance[{48.2, 16.37}, {41.9, 12.5}]', f'{vincenty((48.2, 16.37), (41.9, 12.5)):.1f} km', 'python')
says('distance from Vienna to Rome', '~765 km', 'python')
says('GeoDestination[GeoPosition[{0, 0}], {111319.49, 90}]', '1.0 || 1.00 || 1', 'law')
says('midpoint between 10 N 20 E and 10 N 40 E', '30', 'law')
says('which is further north, Rome or New York', 'rome', 'source')
drawn('map of italy')
drawn('GeoListPlot[{{48.2, 16.37}, {41.9, 12.5}}]')
drawn('GeoRegionValuePlot[{"Italy" -> 3, "Austria" -> 8}]')
drawn('map of europe coloured by population')
drawn('GeoGraphics[{GeoPath[{{48.2, 16.37}, {41.9, 12.5}}]}]')
says('shortest round trip through Vienna, Rome, Paris, Berlin', 'vienna & rome & paris & berlin', 'hand')

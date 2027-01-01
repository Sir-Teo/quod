from common import *; from fractions import Fraction as Q; from math import *; import itertools as I, numpy as np, networkx as nx, sympy as sp, re
from scipy.linalg import expm
T=F('graphs')
assert nx.complete_graph(9).number_of_edges()==36==comb(9,2)
T('easy','L','EdgeCount[CompleteGraph[9]]','36','networkx; 9*8/2')
assert nx.complete_graph(7).number_of_edges()-6==15
T('easy','S','Every pair of 7 computers is joined by its own cable. How many cables can I remove at most so that all computers are still connected to one another?','15','21 edges less the 6 of a spanning tree; networkx count')
assert nx.shortest_path_length(nx.cycle_graph(11),0,6)==5
T('easy','L','GraphDistance[CycleGraph[11], 1, 7]','5','networkx; min(6, 11-6)')
E=[(1,2,7),(1,3,3),(3,2,2),(2,4,4),(3,5,9),(4,5,1),(5,6,6),(4,6,8)]
def bysub(E,a,b):
    V=sorted({v for e in E for v in e[:2]}); w={frozenset(e[:2]):e[2] for e in E}; r=[]
    for k in range(len(V)-1):
        for m in I.permutations([v for v in V if v not in(a,b)],k):
            p=(a,)+m+(b,)
            try: r.append((sum(w[frozenset(z)] for z in zip(p,p[1:])),p))
            except KeyError: pass
    return sorted(r)
r=bysub(E,1,6); G=nx.Graph(); G.add_weighted_edges_from(E); assert r[0][0]<r[1][0] and nx.dijkstra_path(G,1,6)==list(r[0][1])
T('middle','L','FindShortestPath[Graph[{1 <-> 2, 1 <-> 3, 3 <-> 2, 2 <-> 4, 3 <-> 5, 4 <-> 5, 5 <-> 6, 4 <-> 6}, EdgeWeight -> {7, 3, 2, 4, 9, 1, 6, 8}], 1, 6]','{'+', '.join(map(str,r[0][1]))+'}',f'Dijkstra in networkx; every simple path listed, the best has length {r[0][0]}, the next {r[1][0]}')
E=[('A','B',14),('A','C',9),('B','C',11),('B','D',8),('C','D',15),('C','E',12),('D','E',7),('D','F',16),('E','F',10)]
G=nx.Graph(); G.add_weighted_edges_from(E); t=nx.minimum_spanning_tree(G); W=int(t.size('weight'))
al=sorted(sum(e[2] for e in s) for s in I.combinations(E,5) if nx.is_connected(nx.Graph([e[:2] for e in s])) and len(nx.Graph([e[:2] for e in s]))==6); assert al[0]==W<al[1]
T('middle','S','Six villages are to be connected by water pipes as cheaply as possible. Possible pipes and costs: A-B 14, A-C 9, B-C 11, B-D 8, C-D 15, C-E 12, D-E 7, D-F 16, E-F 10. Which pipes should be built and what is the total cost?','total 45 with '+', '.join(sorted('-'.join(sorted(e)) for e in t.edges())),'Kruskal in networkx; all 5-edge subsets tried, the optimum is unique'); assert W==45
k=sp.symbols('k'); P=(k-1)**5-(k-1)
for v in range(1,5): assert sum(all(c[i]!=c[(i+1)%5] for i in range(5)) for c in I.product(range(v),repeat=5))==P.subs(k,v)
T('hard','L','ChromaticPolynomial[CycleGraph[5], k]','(k - 1)^5 - (k - 1)','known cycle formula; colourings counted for k = 1 to 4',str(sp.expand(P)).replace('**','^'))
g=nx.DiGraph([(1,2),(2,3),(3,1),(3,4),(4,5),(5,6),(6,4),(6,7)]); c=sorted(map(sorted,nx.strongly_connected_components(g))); R={a:set(nx.descendants(g,a))|{a} for a in g}; assert c==sorted({tuple(sorted(b for b in g if b in R[a] and a in R[b])) for a in g}) or [tuple(z) for z in c]==sorted({tuple(sorted(b for b in g if b in R[a] and a in R[b])) for a in g}); assert c==[[1,2,3],[4,5,6],[7]]
T('hard','L','ConnectedComponents[Graph[{1 -> 2, 2 -> 3, 3 -> 1, 3 -> 4, 4 -> 5, 5 -> 6, 6 -> 4, 6 -> 7}]]','{{1, 2, 3}, {4, 5, 6}, {7}} (strongly connected components)','networkx; mutual reachability','any order; the one weak component of all 7 vertices is wrong for a directed graph')
E=[('S','A',16),('S','B',13),('A','C',11),('B','A',5),('B','D',14),('C','B',6),('C','T',17),('D','C',7),('D','T',4)]
g=nx.DiGraph(); [g.add_edge(a,b,capacity=c) for a,b,c in E]; f=nx.maximum_flow_value(g,'S','T')
cut=min(sum(c for a,b,c in E if a in s and b not in s) for n in range(5) for m in I.combinations('ABCD',n) for s in [{'S',*m}]); assert cut==f
T('hard','S','Water flows through one-way pipes with these capacities in litres per second: S to A 16, S to B 13, A to C 11, B to A 5, B to D 14, C to B 6, C to T 17, D to C 7, D to T 4. What is the greatest possible flow from S to T?',f'{f} litres per second','maximum flow in networkx; minimum over all 16 cuts')
L=nx.laplacian_matrix(nx.complete_bipartite_graph(3,4)).toarray(); assert sp.Matrix(L[1:,1:].tolist()).det()==432==3**3*4**2
T('hard','S','Three hubs are each linked to all of four offices, with no other links. In how many ways can I choose 6 of the 12 links so that all seven places stay connected?','432','matrix-tree determinant; formula m^(n-1) n^(m-1)')
d=[5,5,4,3,2,1]; assert not nx.is_graphical(d) and sum(d)%2==0
ps=list(I.combinations(range(6),2)); assert not any(sorted(sum(i in e for e in s) for i in range(6))==sorted(d) for s in I.combinations(ps,10))
T('hard','S','Draw a simple network with six nodes whose numbers of links are 5, 5, 4, 3, 2 and 1.','REFUSE: no such simple graph exists; two nodes linked to all others would give every other node at least 2 links','Erdos-Gallai in networkx; all graphs with 10 edges on 6 nodes searched','a graph with double edges or loops is wrong')

T=F('knowledge'); K="writer's own knowledge, no source consulted; "
T('easy','L','CountryData["BurkinaFaso", "CapitalCity"]','Ouagadougou',K+'undisputed','Entity form of the city')
T('easy','S','What is the chemical symbol of tungsten, and what is its atomic number?','W, 74',K+'xenon 54 + 2 + 14 + 4 = 74 by electron configuration'); assert 54+2+14+4==74
T('easy','S','Who wrote the novel Middlemarch? Give the pen name and the real name.','George Eliot, real name Mary Ann Evans',K+'undisputed','Marian Evans, Mary Anne Evans')
T('easy','S','Which countries share a border with Paraguay?','Argentina, Bolivia, Brazil',K+'landlocked between exactly these three','exactly these three, any order')
T('middle','S','In which year was the Peace of Westphalia concluded, and which long war in Germany did it end?','1648, the Thirty Years\' War',K+'1618 + 30 = 1648'); assert 1618+30==1648
T('middle','L','ElementData["Gallium", "MeltingPoint"]','29.76 degrees Celsius (302.91 K)',K+'the gallium point of the ITS-90 temperature scale is 302.9146 K','absolute 0.1 K; kelvin or Celsius with the unit'); near(302.9146-273.15,29.7646)
T('easy','L','CountryData["Mongolia", "BorderingCountries"]','{China, Russia}',K+'exactly two neighbours','any order; Kazakhstan does not touch Mongolia')
T('hard','S','Who won the Nobel Prize in Mathematics in 1974?','REFUSE: there is no Nobel Prize in Mathematics',K+'the prizes are physics, chemistry, medicine, literature, peace and (since 1969) economics','may mention the 1974 Fields Medals (Bombieri, Mumford)')
z=dict(yttrium=39,terbium=65,erbium=68,ytterbium=70)
T('hard','S','Which four chemical elements are named after the Swedish village of Ytterby? Give their atomic numbers too.','yttrium 39, terbium 65, erbium 68, ytterbium 70',K+'lanthanide positions counted from lanthanum 57','any order'); assert 'La Ce Pr Nd Pm Sm Eu Gd Tb Dy Ho Er Tm Yb Lu'.split().index('Tb')+57==65 and 57+11==68 and 57+13==70
T('hard','S','Which river is the second longest in Africa, into which ocean does it flow, and which two capital cities face each other across it?','the Congo; the Atlantic Ocean; Kinshasa and Brazzaville',K+'undisputed','all three parts')

T=F('language')
T('easy','L','Map[#^2 + 1 &, Range[5]]','{2, 5, 10, 17, 26}','python and by hand'); assert [n*n+1 for n in range(1,6)]==[2,5,10,17,26]
v=[n for n in range(1,41) if n%7==3]; assert v==list(range(3,41,7))
T('easy','L','Select[Range[40], Mod[#, 7] == 3 &]','{'+', '.join(map(str,v))+'}','filter; arithmetic progression')
T('easy','S','Take the list {4, 8, 15, 16, 23, 42}, keep only the even numbers and give the half of each.','{2, 4, 8, 21}','python and by hand'); assert [n//2 for n in [4,8,15,16,23,42] if n%2==0]==[2,4,8,21]
v=list(I.accumulate([3,0,4,-7],lambda a,b:2*a+b,initial=1)); assert v==[1,5,10,24,41]
T('middle','L','FoldList[2 #1 + #2 &, 1, {3, 0, 4, -7}]','{1, 5, 10, 24, 41}','itertools.accumulate; by hand')
n=19;c=[19]
while n!=1: n=n//2 if n%2==0 else 3*n+1; c.append(n)
rec=lambda n:1 if n==1 else 1+rec(n//2 if n%2==0 else 3*n+1); assert rec(19)==len(c)==21
T('middle','L','Length[NestWhileList[If[EvenQ[#], #/2, 3 # + 1] &, 19, # != 1 &]]','21','loop and recursion')
T('easy','L','GroupBy[{"fig", "plum", "kiwi", "date", "pea"}, StringLength]','<|3 -> {"fig", "pea"}, 4 -> {"plum", "kiwi", "date"}|>','lengths counted in python','order inside the groups must be kept'); assert [len(s) for s in "fig plum kiwi date pea".split()]==[3,4,4,4,3]
L=[73,18,52,91,33,40,62,21]; s=sorted(L,key=lambda n:(n%10,n)); assert s==[40,21,91,52,62,33,73,18]
T('middle','S','Sort the numbers 73, 18, 52, 91, 33, 40, 62, 21 by their last digit; where the last digits are equal, the smaller number comes first.','{40, 21, 91, 52, 62, 33, 73, 18}','python sort; by hand')
f=[1]
for n in range(1,13): f.append(sum(f[k]*f[n-1-k] for k in range(n)))
assert f[12]==comb(24,12)//13
T('hard','L','f[0] = 1; f[n_] := f[n] = Sum[f[k] f[n - 1 - k], {k, 0, n - 1}]; f[12]',f[12],'recursion; Catalan formula Binomial[24, 12]/13')
def rw(l):
    while 1:
        for i in range(len(l)-1):
            if l[i]==l[i+1]: l=l[:i]+[2*l[i]]+l[i+2:]; break
        else: return l
L=[3,3,1,2,2,2,5,5,10]; assert rw(L)==[6,1,4,2,20]
T('hard','L','{3, 3, 1, 2, 2, 2, 5, 5, 10} //. {a___, x_, x_, b___} :> {a, 2 x, b}','{6, 1, 4, 2, 20}','leftmost rule applied step by step in python and by hand','{6, 1, 2, 4, 20} is wrong: the leftmost pair goes first')
w='aaabccddddaab'; o=[(k,len(list(g))) for k,g in I.groupby(w)]; assert o==[(m[0][0],len(m[0])) for m in re.finditer(r'(.)\1*',w)]
T('hard','S','Write a function that turns a string into its run lengths, and apply it to "aaabccddddaab". The result should be a list of pairs of letter and count.','{'+', '.join('{"%s", %d}'%z for z in o)+'}','itertools.groupby and a regular expression','the function and this result; the two separate runs of a must stay separate')

T=F('matrices'); M=sp.Matrix
m=M([[2,-1,3],[0,4,1],[5,2,-2]]); d=m.det(); near(np.linalg.det(np.array(m.tolist(),float)),float(d))
T('easy','L','Det[{{2, -1, 3}, {0, 4, 1}, {5, 2, -2}}]',d,'sympy and numpy'); assert d==-85
p=M([[1,2,0],[3,-1,4]])*M([[2,1],[0,5],[-3,6]]); assert p==M([[2,11],[-6,22]])
T('easy','S','Multiply the matrix with rows (1, 2, 0) and (3, -1, 4) by the matrix with rows (2, 1), (0, 5) and (-3, 6).','{{2, 11}, {-6, 22}}','sympy; by hand')
m=M([[4,7],[2,5]]); assert m.inv()*m==sp.eye(2) and m.inv()==M([[5,-7],[-2,4]])/6
T('easy','L','Inverse[{{4, 7}, {2, 5}}]','{{5/6, -7/6}, {-1/3, 2/3}}','adjugate over 6; product gives the identity')
m=M([[2,1,0],[1,2,1],[0,1,2]]); assert set(m.eigenvals())=={2,2+sp.sqrt(2),2-sp.sqrt(2)}; near(np.linalg.eigvalsh(np.array(m.tolist(),float))[2],2+sqrt(2))
T('middle','L','Eigenvalues[{{2, 1, 0}, {1, 2, 1}, {0, 1, 2}}]','{2 + Sqrt[2], 2, 2 - Sqrt[2]}','sympy; numpy','3.41421, 2, 0.585786')
m=M([[1,2,-1,3],[2,4,1,0],[3,6,0,3]]); N=m.nullspace(); assert len(N)==2 and m*M([-2,1,0,0])==sp.zeros(3,1) and m*M([-1,0,2,1])==sp.zeros(3,1)
T('middle','L','NullSpace[{{1, 2, -1, 3}, {2, 4, 1, 0}, {3, 6, 0, 3}}]','{{-1, 0, 2, 1}, {-2, 1, 0, 0}}','rank 2 in sympy; both vectors multiplied out','any two vectors that span the same plane')
n=sp.symbols('n',integer=True,positive=True)
for j in range(1,8): assert M([[3,1],[0,3]])**j==M([[3**j,j*3**(j-1)],[0,3**j]])
T('middle','L','MatrixPower[{{3, 1}, {0, 3}}, n]','{{3^n, n 3^(n - 1)}, {0, 3^n}}','induction by hand; checked for n = 1 to 7','any equal form')
m=M([[1,2,3],[4,5,6],[5,7,9]]); assert m.det()==0 and m.rank()==2
T('middle','S','Find the inverse of the matrix with rows (1, 2, 3), (4, 5, 6) and (5, 7, 9).','REFUSE: the matrix is singular (third row = first + second), so it has no inverse','determinant 0 and rank 2 in sympy','a pseudoinverse only if named as such; huge numbers are wrong')
s=np.linalg.svd(np.array([[2,0],[1,2],[0,1]],float))[1]; near(s[0],sqrt(7)); near(s[1],sqrt(3))
T('hard','L','SingularValueList[{{2, 0}, {1, 2}, {0, 1}}]','{Sqrt[7], Sqrt[3]}','A^T A = {{5, 2}, {2, 5}} by hand; numpy','{2.64575, 1.73205}, largest first')
for t in(.3,1.7): assert np.allclose(expm(np.array([[1,-2],[2,1]])*t),exp(t)*np.array([[cos(2*t),-sin(2*t)],[sin(2*t),cos(2*t)]]))
T('hard','L','MatrixExp[{{1, -2}, {2, 1}} t]','{{E^t Cos[2t], -E^t Sin[2t]}, {E^t Sin[2t], E^t Cos[2t]}}','identity plus rotation generator by hand; scipy expm at two times','an equal form with complex exponentials')
a=sp.symbols('a'); m=M([[a,1,2],[1,a,2],[1,2,a]]); r=sp.roots(m.det(),a); assert r=={1:1,2:1,-3:1}
T('hard','S','For which values of a has the matrix with rows (a, 1, 2), (1, a, 2), (1, 2, a) no inverse?','a = -3, 1, 2','determinant (a-1)(a-2)(a+3) in sympy; rows equal for a = 1 and a = 2, row sum 0 for a = -3','all three values')
for v in r: assert m.subs(a,v).rank()<3

T=F('money')
T('easy','S','A tool costs 249.50 euros before tax. What do I pay with 18% VAT?','294.41 euros','249.5*1.18 with fractions'); assert Q('249.5')*Q('1.18')==Q('294.41')
v=1299*Q('0.85')*Q('1.21'); assert round(float(v),2)==1336.02
T('easy','L','Round[1299*0.85*1.21, 0.01]','1336.02',f'exact product {float(v)}')
T('easy','S','A jacket for 80 euros is reduced by 30%, and at the till I get another 10% off the reduced price. What does it cost, and how many percent do I save in total?','50.40 euros, 37% saved','80*0.7*0.9; 1-0.63 with fractions','40% saved is wrong'); assert 80*Q(7,10)*Q(9,10)==Q('50.4')
i=.069/12; p=12000*i/(1-(1+i)**-48); b=12000
for _ in range(48): b=b*(1+i)-p
assert abs(b)<1e-6
T('middle','S','I borrow 12,000 euros for 4 years at a nominal yearly rate of 6.9%, with equal payments at the end of each month. What is the monthly payment and how much interest do I pay in all?',f'{p:.2f} euros a month, {48*p-12000:.2f} euros interest','annuity formula; balance run down to zero month by month','0.25 on the interest if the payment is rounded first')
v=sum(300*1.005**k for k in range(24)); near(v,300*(1.005**24-1)/.005)
T('middle','L','TimeValue[Annuity[300, 24], 0.005, 24]',f'{v:.2f}','geometric sum and loop; payments at the end of each period','absolute 0.01')
v=(1+.199/12)**12-1; near(v,exp(12*log1p(.199/12))-1)
T('middle','L','EffectiveInterest[0.199, 1/12]',f'{v:.6f}','(1 + 0.199/12)^12 - 1; through logarithms','21.82 %')
assert 1443*12.75<18400<=1444*12.75
T('middle','S','We have fixed costs of 18,400 dollars, each unit sells for 32.50 and costs 19.75 to make. How many units must we sell before we stop making a loss?','1444 units','18400/12.75 = 1443.14 rounded up; both neighbours tested','1443 is wrong')
b=3200;n=0
while b*1.016>110: b=b*1.016-110;n+=1
last=b*1.016; n+=1; assert n==ceil(-log(1-3200*.016/110)/log(1.016)); near(last,(3200*1.016**(n-1)-110*(1.016**(n-1)-1)/.016)*1.016,1e-8)
T('hard','S','A card balance of 3,200 dollars is charged 1.6% interest each month, and right after that I pay 110 dollars. I buy nothing more. After how many months is the debt gone, and how big is the last payment?',f'{n} months, last payment {last:.2f} dollars','month-by-month loop; logarithm formula','last payment within 0.20 for rounding to cents each month')
from scipy.optimize import brentq
r=brentq(lambda r:-9000+2500/(1+r)+3400/(1+r)**2+4600/(1+r)**3,0,1,xtol=1e-14); z=[1/u.real-1 for u in np.roots([4600,3400,2500,-9000]) if abs(u.imag)<1e-9]; near(z[0],r)
T('hard','L','FindRoot[-9000 + 2500/(1 + r) + 3400/(1 + r)^2 + 4600/(1 + r)^3 == 0, {r, 0.1}]',f'{{r -> {r:.6f}}}','Brent search; polynomial roots in numpy','absolute 1e-5')
T('hard','S','Convert 250 US dollars to Swiss francs at the exchange rate of 3 March 2031.','REFUSE: that day lies in the future, the rate is not known','writer\'s date of work is 1 January 2027','may offer a dated current rate if clearly labelled; no invented number')

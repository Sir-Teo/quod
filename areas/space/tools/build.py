# Makes the tables of this area: build.py <folder with the fetched files>. DATA-LICENSES.md says where they come from.
import sys,json,re,html,csv,math,os,collections
D=sys.argv[1]+"/"; O=os.path.dirname(os.path.abspath(__file__))+"/../data/"
os.makedirs(O,exist_ok=True)
con=json.load(open(D+"gh/con.json"))["features"]; ar=json.load(open(D+"areas.json"))
ABB={f["id"]:f["properties"]["name"].replace("Bootes","Boötes") for f in con}
ABB["Ser"]="Serpens"; ABB["CrA"]="Corona Australis"
def g(x,n=3):
    if x in(None,""): return ""
    x=float(x)
    if x==0: return "0"
    s=f"{x:.{n}g}"; return repr(int(float(s))) if abs(float(s))>=10**(n-1) or float(s).is_integer() else (s if "e" not in s else f"{float(s):.{n+2}f}".rstrip("0"))
def save(n,head,rows):
    with open(O+n,"w") as f: f.write(head+"\n"+"\n".join("\t".join(str(c) for c in r).rstrip("\t") for r in rows)+"\n")
    print(n,len(rows),os.path.getsize(O+n))
wd={}
for l in open(D+"wd.jsonl"):
    d=json.loads(l); wd[d["title"]]=d
def best(d,p,k=1):
    r=d["c"].get(p,[]); r=[x for x in r if x["r"]=="preferred"] or [x for x in r if x["r"]=="normal"]
    return [x["v"] for x in r if x["v"]][:k]
U={"Q531":1,"Q12129":3.261564,"Q11929860":3261.564,"Q3773454":3261564,"Q650371":1}
def far(d):
    a=[float(v[0])*U[v[1]] for v in best(d,"P2583",3) if v[1] in U]; p=best(d,"P2214"); p=[3261.564/float(p[0][0])] if p and float(p[0][0])>.3 else []
    return a,p
def vmag(d):
    m=[x["v"][0] for x in d["c"].get("P1215",[]) if x["q"].get("P1227")==["Q4892529"]]; return g(float(m[0])) if m else ""
# ---------- stars
TIT={"Beta_Centauri":"Hadar","Lambda_Scorpii":"Shaula","Gamma_Crucis":"Gacrux","Beta_Tauri":"Elnath","Beta_Carinae":"Miaplacidus","Epsilon_Orionis":"Alnilam","Zeta_Orionis":"Alnitak","Alpha_Persei":"Mirfak","Alpha_Ursae_Majoris":"Dubhe","Epsilon_Ursae_Majoris":"Alioth","Eta_Ursae_Majoris":"Alkaid","Delta_Canis_Majoris":"Wezen","Beta_Aurigae":"Menkalinan","Gamma_Geminorum":"Alhena","Beta_Andromedae":"Mirach","Beta_Ceti":"Diphda","Kappa_Orionis":"Saiph","Gamma_Leonis":"Algieba","Delta_Orionis":"Mintaka","Alpha_Cassiopeiae":"Schedar","Epsilon_Canis_Majoris":"Adhara","Stephenson_2_DFK_1":"Stephenson 2-18"}
G=dict(alf="alpha",bet="beta",gam="gamma",**{"del":"delta"},eps="epsilon",zet="zeta",eta="eta",tet="theta",iot="iota",kap="kappa",lam="lambda",mu="mu",nu="nu",ksi="xi",omi="omicron",pi="pi",rho="rho",sig="sigma",tau="tau",ups="upsilon",phi="phi",chi="chi",psi="psi",ome="omega"); G["mu."]="mu"
gen={f["id"]:f["properties"]["gen"] for f in con}
csn={}
for l in open(D+"csn.txt"):
    if l[0] in "#$" or not l.strip(): continue
    c=l[36:].split(); n=l[18:35].strip()
    m=re.match(r"(.{18})(.{18})(.{13}) ?(\S+)\s+(\S+)\s+(\S+)\s+(\S+)\s+(\S+)\s+(\S+)\s+(\S+)\s+(\S+)",l)
    if not m: continue
    code=m[4]; b=re.match(r"([a-z]+\.?)(\d*)$",code); by=""
    if b and b[1] in G and m[6] in gen: by=G[b[1]]+(" "+b[2].lstrip("0") if b[2] else "")+" "+gen[m[6]].lower()
    csn[n]=(m[3].strip(),m[6],m[9],by,m[1].strip())
ALIAS={"Polaris":["north star","pole star","polar star","northern star","polestar"],"Sirius":["dog star"],"Alpha Centauri":["alpha cen","rigil kentaurus","toliman","alpha centauri a","alpha centauri b"],"Proxima Centauri":["proxima","proxima cen"],"Barnard's Star":["barnards star"],"Tabby's Star":["boyajian's star","kic 8462852"],"Sagittarius A*":["sagittarius a","sgr a*","sgr a","black hole in the center of the milky way","black hole in the centre of the milky way","black hole at the center of the milky way"],"Luyten 726-8":["uv ceti"],"Stephenson 2-18":["stephenson 2 dfk 1","stephenson 2 18"],"Vega":[],"Hadar":["agena"],"Betelgeuse":["beteigeuze","betelgeuze","beetlejuice star"],"Antares":[],"Algol":["demon star"],"UY Scuti":[],"Aldebaran":["aldeberan"],"Regulus":[],"Mimosa":["becrux"],"Lalande 21185":[],"Capella":[]}
NOTE={"Alnilam":"Its distance is hard to measure. Estimates go from about 1,200 to 2,000 light years","Alpha Centauri":"Three stars: two like the Sun, which go round each other in about 80 years, and the faint Proxima Centauri, which is the nearest","Deneb":"Its distance is hard to measure. Estimates go from about 1,400 to 2,600 light years","Betelgeuse":"Its distance is hard to measure, and it changes its brightness","UY Scuti":"Once called the largest star. A better distance made it smaller","Stephenson 2-18":"Whether it is so far away, and therefore so large, is disputed","Polaris":"It stands almost above the North Pole, so it hardly moves in the night. It is not among the forty brightest stars","Mira":"Its brightness changes in 332 days, and in between nobody sees it without a telescope","Algol":"It is dimmed every 2.87 days, when a fainter star passes in front of it","Eta Carinae":"Two very heavy stars in a cloud. One of them will explode one day","Sagittarius A*":"No star, but the black hole in the middle of the Milky Way","Cygnus X-1":"A blue giant and a black hole, which go round each other. The figures are those of the giant","Crab Pulsar":"A neutron star that turns 30 times in a second, left over from an explosion seen in 1054","Antares":"Red, and larger than the orbit of Mars","TRAPPIST-1":"A small red star with seven planets as large as the Earth","Sirius":"With a white dwarf that goes round it in 50 years","Vega":"In about 12,000 years it will be the star of the north","Thuban":"The star of the north when the pyramids were built"}
DROP={("Teegarden's Star","T"),("Proxima Centauri","T"),("Eta Carinae","R"),("Eta Carinae","S"),("Alpha Centauri","S"),("Luyten's Star","M"),("Mira","R"),("Alpha Centauri","T")}
star6=[(f["geometry"]["coordinates"],f["properties"]["mag"],str(f["id"])) for f in json.load(open(D+"gh/stars6.json"))["features"]]
SN=json.load(open(D+"gh/starnames.json")); by=collections.defaultdict(list)
for c,m,i in star6:
    if i in SN and SN[i].get("c"): by[SN[i]["c"]].append((m,SN[i]["name"],SN[i]["bayer"] or SN[i]["flam"],c))
NAMED={v["name"]:k for k,v in SN.items() if v["name"]}; HIP={i:m for _,m,i in star6}
rows=[]; used=set()
for t,d in wd.items():
    if d["g"]!="star": continue
    key=TIT.get(t) or t.replace("_(star)","").replace("_"," ")
    if key=="Van Maanen 2": key="Van Maanen's Star"
    n=csn.get(key) or next((c for k,c in csn.items() if c[3] and c[3]==key.lower()),None)
    if n and key not in csn: nm=next(k for k,c in csn.items() if c is n); used.add(nm); extra=[nm.lower()]
    else: used.add(key); extra=[]
    a,p=far(d); L=p[0] if key in("Hadar","Spica","Bellatrix","Saiph") else a[0] if a else p[0] if p else None
    if a and p and abs(a[0]/p[0]-1)>.12: print("DIST",key,a,p)
    conq=best(d,"P59"); 
    ly=""if L is None else (f"{L:.2f}" if L<20 else g(L,3 if L<1000 else 2))
    # Parallax 747.17 mas: Kervella and others 2016, arXiv 1610.06185
    if key=="Alpha Centauri": ly="4.37"
    mag=n[2] if n else vmag(d); 
    con_=n[1] if n else {"Q10538":"CMa","Q8844":"Cen","Q8853":"Leo","Q8918":"UMa","Q8839":"Cet","Q8866":"Sgr","Q9256":"And","Q10409":"PsA","Q8842":"Vir","Q8921":"Cyg","Q10450":"Ind","Q10486":"Pic","Q9305":"CMi","Q10584":"Ari","Q10529":"Sct","Q10468":"Cep","Q8837":"Dor","Q10576":"Aqr","Q10470":"Car","Q10570":"Tau","Q10580":"Lib","Q8679":"Psc","Q8864":"Peg","Q10433":"Eri","Q8906":"Oph","Q8860":"Ori"}.get(conq[0] if conq else "","?"+str(conq))
    q=lambda x,u: next((g(v[0]) for v in best(d,x) if v[1]==u),"")
    sp=(best(d,"P215") or [""])[0]
    R=dict(S=sp if len(sp)<14 else sp[:0] or sp.split("+")[0].strip(),T=q("P6879","Q11579"),R=q("P2120","Q48440"),M=q("P2067","Q180892"))
    for k in R:
        if (key,k) in DROP: R[k]=""
    al=[x for x in extra+([n[3]] if n and n[3] else [])+([t.replace("_"," ").lower()] if t in TIT else [])+ALIAS.get(key,[]) if x!=key.lower() and not(key=="Proxima Centauri" and x=="alpha centauri") and x!="proxima centauri"]
    if key=="Alpha Centauri": mag="-0.27"
    h=HIP.get(NAMED.get(nm if extra else key))
    if h is not None and key!="Alpha Centauri" and float(mag)-h>.15: print("double",key,mag,h); mag=f"{h:.2f}"
    rows.append([key,"|".join(dict.fromkeys(al)),con_,mag.replace("+",""),ly,R["S"],R["T"],R["R"],R["M"],NOTE.get(key,"")])
for n,c in csn.items():
    if not re.match(r"-?[\d.]+$",c[2]): print("mag?",n,c); continue
    if n in used or float(c[2])>6.5: continue
    al=[x for x in([c[3]] if c[3] else [])+([c[4].lower()] if c[4].lower()!=n.lower() else [])]
    rows.append([n,"|".join(al),c[1],c[2]])
bad=[r for r in rows if r[2] not in ABB]; print("con?",bad)
save("stars.txt","Named stars: names, constellations and brightness of the IAU Catalog of Star Names of 4 April 2022 (CC BY); distance, spectrum, temperature, size and mass of Wikidata of 25 December 2026 (CC0)",rows)
STAR=rows
# ---------- constellations and figures
ENG={"Aqr":"Water Carrier","UMa":"Great Bear","UMi":"Little Bear","Cap":"Sea Goat","Cas":"Queen Cassiopeia","And":"Princess Andromeda","Cep":"King Cepheus","Ori":"Hunter","Per":"Hero Perseus","Oph":"Serpent Bearer","Her":"Hero Hercules","Peg":"Winged Horse","Cha":"Chameleon","Hya":"Water Snake","Hyi":"Little Water Snake","Vir":"Virgin","Gem":"Twins","Tau":"Bull","Aql":"Eagle","Cru":"Southern Cross","Ind":"Indian","Nor":"Carpenter's Square","Pic":"Painter's Easel","Men":"Table Mountain","Pyx":"Ship's Compass"}
EN={"And":"the princess Andromeda","Cas":"the queen Cassiopeia","Cep":"the king Cepheus","Hyi":"the male water snake","Hya":"the water snake"}
ZOD={"Ari","Tau","Gem","Cnc","Leo","Vir","Lib","Sco","Sgr","Cap","Aqr","Psc"}
rows=[]; seen=set()
for f in con:
    i=f["id"]; p=f["properties"]
    if i in("Ser1","Ser2"): i="Ser"
    if i in seen: continue
    seen.add(i); ra,de=f["geometry"]["coordinates"]; b=min(by[i]) if by[i] else ("","","")
    rows.append([i,ABB.get(i,p["name"]),p["gen"],ENG.get(i,p["en"].replace("\u2005"," ")),round(ar[i],1),round(ra%360/15,1),round(de),"z" if i in ZOD else "",b[1].replace("Rigil Kentaurus","Alpha Centauri"),-0.27 if i=="Cen" else b[0], sum(1 for x in by[i] if x[0]<=4.0)])
print(len(rows),"cons"); [print(r) for r in rows if r[0] in("Ori","UMa","Cru","Ser","Cen","Psc","Aqr","Oph","Equ","Mic")]
save("constellations.txt","The 88 constellations: names and places of d3-celestial (Olaf Frohn, BSD licence), areas worked out from the borders of the IAU (Roman 1987, CDS VI/42), brightest star of Hipparcos",rows)
def near(q):
    r,m,i=min(((((q[0]-c[0]+180)%360-180)*math.cos(math.radians(q[1])))**2+(q[1]-c[1])**2,m,i) for c,m,i in star6); return (m,SN.get(i,{}).get("name","").replace("Rigil Kentaurus","Alpha Centauri")) if r<.05 else (None,"")
fig=[]
for f in json.load(open(D+"gh/lines.json"))["features"]:
    i=f["id"]; pts={}; out=[]
    for line in f["geometry"]["coordinates"]:
        s=[]
        for q in line:
            k=(round(q[0]%360,1),round(q[1],1)); 
            if k not in pts: pts[k]=(len(pts),near(q))
            s.append(str(pts[k][0]))
        out.append(" ".join(s))
    fig.append([i," ".join(f"{k[0]:g},{k[1]:g},{'' if v[1][0] is None else round(v[1][0],1)}{','+v[1][1].replace(' ','_') if v[1][1] and v[1][0]<3.2 else ''}" for k,v in pts.items()),";".join(out)])
save("figures.txt","The usual lines of the constellations, d3-celestial (Olaf Frohn, BSD licence): stars as right ascension, declination, brightness; then the lines by number",fig)
print("no star",sum(p.endswith(",") for f in fig for p in f[1].split()))

# ---------- galaxies, nebulae, clusters
mn={f["id"]:f["properties"] for f in json.load(open(D+"gh/messier.json"))["features"]}; mj=json.load(open(D+"mess.json"))
SORT={"snr":"what is left of an exploded star","gc":"globular cluster","oc":"open cluster","sfr":"nebula in which stars are born","pn":"planetary nebula","s":"spiral galaxy","e":"elliptical galaxy","i":"irregular galaxy","rn":"reflection nebula","pos":"group of stars"}
CAB={v:k for k,v in ABB.items()}
NICE={1:"Crab Nebula",6:"Butterfly Cluster",7:"Ptolemy Cluster",8:"Lagoon Nebula",11:"Wild Duck Cluster",13:"Hercules Cluster",16:"Eagle Nebula",17:"Omega Nebula",20:"Trifid Nebula",24:"Sagittarius Star Cloud",27:"Dumbbell Nebula",31:"Andromeda Galaxy",33:"Triangulum Galaxy",42:"Orion Nebula",43:"De Mairan's Nebula",44:"Beehive Cluster",45:"Pleiades",51:"Whirlpool Galaxy",57:"Ring Nebula",63:"Sunflower Galaxy",64:"Black Eye Galaxy",76:"Little Dumbbell Nebula",81:"Bode's Galaxy",82:"Cigar Galaxy",83:"Southern Pinwheel Galaxy",87:"Virgo A",97:"Owl Nebula",101:"Pinwheel Galaxy",104:"Sombrero Galaxy"}
MORE={1:["crab nebula"],8:[],13:["great cluster in hercules","great hercules cluster","globular cluster in hercules"],16:["pillars of creation"],17:["swan nebula","horseshoe nebula"],31:["andromeda galaxy","andromeda","andromeda nebula","great andromeda nebula"],42:["great orion nebula","great nebula in orion"],44:["praesepe","manger"],45:["seven sisters","subaru star cluster","pleiades cluster"],64:["blackeye galaxy"],87:["m87*"]}
rows=[]
FIX={6:"Sco",18:"Sgr",21:"Sgr",23:"Sgr",24:"Sgr",25:"Sgr",26:"Sct",29:"Cyg",34:"Per",36:"Aur",37:"Aur",38:"Aur",39:"Cyg",40:"UMa",41:"CMa",47:"Pup",50:"Mon",52:"Cas",73:"Aqr",93:"Pup",97:"UMa",103:"Cas"}
SAID={33:3e6,67:2800,76:3400}
for i in range(1,111):
    t=" ".join((mj.get(str(i)) or [])[:2]); p=mn["M%d"%i]
    m=re.search(r"Distance ([\d.,]+) ?(million|billion)? light.years",t,re.I); a=re.search(r"Apparent Magnitude ([\d.]+)",t,re.I); c=re.search(r"constellation (\w+(?: (?:Major|Minor|Venatici|Berenices))?) obj",t)
    d=SAID.get(i) or m and float(m[1].replace(",",""))*{None:1,"million":1e6}[m[2]]; src=""
    w=wd.get(f"Messier_{i}")
    if not d and w:
        x,y=far(w); d=(x or y or [None])[0]; src="w"
    cn=CAB[c[1]] if c else FIX[i]
    if i==52: d=None
    if i==46: a=None
    al=[f"messier {i}",p["desig"].lower()]+([NICE[i].lower()] if i in NICE else [])+MORE.get(i,[])
    rows.append([f"M{i}","|".join(dict.fromkeys(al)),NICE.get(i,""),SORT[p["type"]],cn,a[1] if a else p["mag"],int(float(g(d,3))) if d else "",src])
print("no distance",[r[0] for r in rows if r[6]==""])
def W1(t): return wd[t]
for t,al,nice,sort,cn,ly in [("Large_Magellanic_Cloud",["lmc","big magellanic cloud"],"","irregular galaxy","Dor",163000),("Small_Magellanic_Cloud",["smc"],"","irregular galaxy","Tuc",None),("Cartwheel_Galaxy",[],"","ring galaxy","Scl",None),("Centaurus_A",["ngc 5128"],"","galaxy with a black hole that throws out jets","Cen",None),("Sculptor_Galaxy",["ngc 253","silver coin galaxy"],"","spiral galaxy","Scl",None),("IC_1101",[],"","elliptical galaxy","Vir",None),("Helix_Nebula",["ngc 7293","eye of god nebula"],"","planetary nebula","Aqr",None),("Horsehead_Nebula",["barnard 33"],"","dark nebula","Ori",None),("Carina_Nebula",["eta carinae nebula","ngc 3372"],"","nebula in which stars are born","Car",7500),("Cat's_Eye_Nebula",["ngc 6543"],"","planetary nebula","Dra",None),("NGC_6302",["butterfly nebula","bug nebula"],"","planetary nebula","Sco",None),("Tarantula_Nebula",["30 doradus"],"","nebula in which stars are born","Dor",None),("North_America_Nebula",["ngc 7000"],"","nebula in which stars are born","Cyg",None),("Veil_Nebula",["cygnus loop"],"","what is left of an exploded star","Cyg",None),("Hyades_(star_cluster)",["hyades cluster"],"","open cluster","Tau",None),("Omega_Centauri",["ngc 5139"],"","globular cluster","Cen",None),("47_Tucanae",["ngc 104","47 tuc"],"","globular cluster","Tuc",None),("Sagittarius_Dwarf_Spheroidal_Galaxy",["sagittarius dwarf galaxy","sagittarius dwarf"],"","small galaxy that the Milky Way is swallowing","Sgr",None)]:
    d=wd[t]; x,y=far(d); v=ly or (x or y)[0]; print(t,x,y,vmag(d)); q=best(d,"P59"); 
    rows.append([t.replace("_(star_cluster)","").replace("_"," "),"|".join(al),"",sort,cn,"" if "Helix" in t else vmag(d),int(float(g(v,3))),"" if "Carina" in t else "w"])
save("deep.txt","Galaxies, nebulae and star clusters: distance and brightness of NASA's page on the Messier catalog of the Hubble telescope (public domain), those with w of Wikidata (CC0); kinds and names of d3-celestial (BSD)",rows)
# ---------- moons
def hrows(f):
    t=re.sub(r"(?s)<!--.*?-->","",open(D+f,errors="ignore").read())
    return [[re.sub(r"\s+"," ",html.unescape(re.sub(r"<[^>]+>"," ",c))).strip() for c in re.split(r"<t[dh][^>]*>",r)[1:]] for r in re.split(r"<tr[^>]*>",t)[1:]]
disc={}; pl=""; cnt={"Earth":1}
for r in hrows("sd.html"):
    if len(r)==1 and "Satellites of" in r[0]: pl,k=re.match(r".*?Satellites of (?:Dwarf Planet )?(\w+) ?: ?(\d+)",r[0]).groups(); cnt[pl]=int(k)
    elif len(r)>=5 and r[1]!="IAU name": disc[(pl,r[1] or r[2])]=(r[3],r[4])
print(cnt,sum(cnt.values())); 
phy={(r[0],r[1]):r for r in hrows("sp.html") if len(r)>8 and r[0]!="value"}; ele={(r[1],r[2]):r for r in hrows("se.html") if len(r)>14}
rows=[]
for k,r in phy.items():
    if k==("Pluto","Pluto"): continue
    e=ele.get(k); y,w=disc.get(k,("",""))
    if not e: print("noel",k); continue
    rows.append([k[1],"",k[0],r[6],"" if "<" in r[3] or not float(r[3] or 0) else f"{float(r[3])/6.6743e-20:.3g}",g(e[7].rstrip("."),7),g(e[13],5),y,w])
rows.sort(key=lambda r:-float(r[3])); print(rows[:6],[r for r in rows if not r[7]][:5])
save("moons.txt","Moons: size, mass (from GM and G = 6.6743e-20), distance from the planet, time for one turn, discovery: NASA/JPL Solar System Dynamics, 25 December 2026. Known moons then: "+", ".join(f"{a} {b}" for a,b in cnt.items()),rows)
# ---------- small bodies
j=json.load(open(D+"jpl.json")); H=json.load(open(D+"hor.json"))["c"]
def day(jd):
    z=int(jd+.5); a=int((z-1867216.25)/36524.25); a=z+1+a-a//4 if z>=2299161 else z; b=a+1524; c=int((b-122.1)/365.25); d=int(365.25*c); e=int((b-d)/30.6001); m=e-1 if e<14 else e-13
    return f"{c-4716 if m>2 else c-4715}-{m:02}-{b-d-int(30.6001*e):02}"
def nexts(k):
    if k not in H: return ""
    t={}
    for jd,tp,a in H[k]:
        c=round(tp/200); near=[q for q in t if abs(q-tp)<200]; q=near[0] if near else tp
        if q not in t or abs(jd-tp)<t[q][0]: t[q]=(abs(jd-tp),tp)
    return " ".join(day(v[1]) for v in sorted(t.values(),key=lambda v:v[1]) if v[1]>2461200 and v[0]<400)
CN={"1P":["halley","halleys comet","halley's comet"],"2P":["encke"],"3D":["biela"],"67P":["churyumov gerasimenko","chury","rosetta comet","comet 67p"],"109P":["swift tuttle"],"55P":["tempel tuttle"],"12P":["pons brooks","devil comet"],"21P":["giacobini zinner"],"9P":["tempel 1"],"81P":["wild 2"],"96P":["machholz"],"29P":["schwassmann wachmann"],"46P":["wirtanen"],"103P":["hartley 2"],"17P":["holmes"],"C/1995 O1":["hale bopp","hale-bopp"],"C/1996 B2":["hyakutake"],"C/2020 F3":["neowise"],"C/2023 A3":["tsuchinshan atlas","tsuchinshan-atlas"],"C/2006 P1":["mcnaught"],"C/1973 E1":["kohoutek"],"C/2011 W3":["lovejoy"],"C/2012 S1":["ison"],"C/2024 G3":["atlas g3"],"1I":["oumuamua","'oumuamua"],"2I":["borisov"],"3I":["3i atlas","3i/atlas","comet 3i"]}
rows=[]
for k,o in j.items():
    kind,k=k.split(" ",1); ob=o["object"]; el={e["name"]:e["value"] for e in o["orbit"]["elements"]}; ph={p["name"]:p["value"] for p in o.get("phys_par",[])}; d=o.get("discovery",{})
    full=ob["fullname"]; 
    if kind=="com":
        nm=full.split("/",1)[1] if re.match(r"\d+[PD]/",full) else re.search(r"\((.*)\)",full)[1]
        if k=="1I": nm="'Oumuamua"
        name="Comet "+nm if k!="1I" else nm; al=[nm.lower(),"comet "+nm.lower().replace("-"," "),nm.lower().replace("-"," "),k.lower(),full.lower()]+CN.get(k,[])+["comet "+x for x in CN.get(k,[]) if not x.startswith(("comet","'"))]
        if k=="1P": name="Halley's Comet"
        if k=="3I": name="Comet 3I/ATLAS"
        per=float(el["per"])/365.25 if el.get("per") and k not in("1I","2I","3I") else None
        last=day(float(el["tp"])); nx=nexts(k) if k not in("29P","62P") else ""
        if nx and per and 4<per<60 and int(nx[:4])-int(last[:4])>1.6*per: last=""
        if k in("29P","62P"): last=""
        if k=="1P": d={}
        rows.append(["c",name,"|".join(dict.fromkeys(x for x in al if x!=name.lower() and x not in("atlas","comet atlas"))),ph.get("diameter",""),"" if not per or per>1e5 else g(per,3 if per<200 else 2),g(el["q"],3),"","" if ob.get("orbit_class",{}).get("code")=="HYP" else g(el["a"],3),last,nx,(d.get("date")or"").replace("-"," "),d.get("who") or ""])
    else:
        n,nm=re.match(r"(\d+) (.*?) \(",full).groups(); nm=nm.replace("`","'")
        rows.append(["a",nm,"|".join(dict.fromkeys([f"{n} {nm.lower()}","asteroid "+nm.lower()]+(["dwarf planet ceres"] if nm=="Ceres" else [])+(["2024 yr4"] if 0 else []))),g(ph.get("diameter",""),4),g(float(el["per"])/365.25,3),g(el["q"],3),g(ph.get("rot_per",""),4),g(el["a"],3),"","",(d.get("date")or"").replace("-"," "),d.get("who") or ""])
save("small.txt","Comets (c) and asteroids (a): NASA/JPL Small-Body Database, 25 December 2026, and for the returns of comets the osculating elements of JPL Horizons nearest to each return",rows)
for r in rows[:4]+rows[36:44]+rows[-3:]: print(r)
# ---------- exoplanets
P=[r for r in csv.DictReader(open(D+"oec.csv")) if r["list"].startswith("Confirmed")]
rows=[]; seen=set()
for r in P:
    n=re.sub(r"\s+"," ",r["name"].strip())
    if n in seen or not re.search(r" [b-z]$",n): 
        rest=n not in seen
        if not rest: continue
    seen.add(n)
    f=lambda k,m=1,n=3: g(float(r[k])*m,n) if r[k] and re.match(r"-?[\d.eE+-]+$",r[k]) else ""
    rows.append([n,f("mass",317.83),f("radius",11.209),f("period",1,4),f("semimajoraxis"),f("temperature"),r["discoveryyear"],{"transit":"t","RV":"v","microlensing":"l","imaging":"i","timing":"p","astrometry":"a","disk kinematics":"k","":""}[r["discoverymethod"]],f("system_distance",3.261564),f("hoststar_temperature"),f("hoststar_radius")])
rows.sort(key=lambda r:r[0].lower()); print([r for r in rows if r[0] in("51 Peg b","TRAPPIST-1 e","Proxima Centauri b","Proxima Cen b")],[r[0] for r in rows if "roxima" in r[0]])
save("exoplanets.txt","Open Exoplanet Catalogue (Hanno Rein and others, MIT licence), state of October 2023: planets listed as confirmed. Mass and radius in Earths, period in days, distance from the star in au, temperature in K, year, method, distance in light years, star: temperature in K and radius in Suns",rows)
# ---------- launches
R=[l.rstrip("\n").split("\t") for l in open(D+"launch.tsv",errors="replace") if not l.startswith("#")]; R=[r for r in R if r[26][:1] in "OD"]
c=collections.Counter(r[2][:4] for r in R); fa=collections.Counter(r[2][:4] for r in R if r[26][1:2]=="F")
save("launches.txt","Launches to orbit or beyond, tries and failures by year: General Catalog of Artificial Space Objects, J. McDowell, planet4589.org/space/gcat, 24 December 2026 (CC BY 4.0)",[[y,c[y],fa[y]] for y in sorted(c)])

# ---------- missions
M=r"""PS-1|Sputnik 1|sputnik|Soviet Union||The first satellite of all. It beeped for three weeks
PS-2|Sputnik 2|laika\'s flight|Soviet Union||With the dog Laika, the first animal in orbit
Explorer 1|Explorer 1||United States||The first satellite of the United States. It found the belts of radiation round the Earth. In Florida it was still 31 January
Luna-2|Luna 2||Soviet Union||The first thing made by people that hit the Moon
Luna-3|Luna 3||Soviet Union||The first pictures of the far side of the Moon
Vostok|Vostok 1|gagarin\'s flight|Soviet Union|Yuri Gagarin|The first human in space, once round the Earth
MA-6|Mercury-Atlas 6|friendship 7|United States|John Glenn|The first American in orbit
Vostok-6|Vostok 6||Soviet Union|Valentina Tereshkova|The first woman in space
Mariner 2|Mariner 2||United States||The first to reach another planet: it flew past Venus on 14 December 1962
Mariner 4|Mariner 4||United States||The first close pictures of Mars, on 14 July 1965
Voskhod-2|Voskhod 2||Soviet Union|Pavel Belyayev, Alexei Leonov|The first walk in space, by Leonov
Luna-9|Luna 9||Soviet Union||The first soft landing on the Moon
Gemini 8|Gemini 8||United States|Neil Armstrong, David Scott|The first docking of two spacecraft
Apollo 8|Apollo 8||United States|Frank Borman, James Lovell, William Anders|The first people who flew round the Moon
Apollo 9|Apollo 9||United States|James McDivitt, David Scott, Rusty Schweickart|A test of the lunar module near the Earth
Apollo 10|Apollo 10||United States|Thomas Stafford, John Young, Eugene Cernan|A rehearsal that went down to 15 km above the Moon
Apollo 11|Apollo 11|moon landing;first moon landing|United States|Neil Armstrong, Buzz Aldrin, Michael Collins|The first people on the Moon: landed on 20 July 1969, back on 24 July 1969
Apollo 12|Apollo 12||United States|Pete Conrad, Richard Gordon, Alan Bean|The second landing of people on the Moon, back on 24 November 1969
Apollo 13|Apollo 13||United States|James Lovell, Jack Swigert, Fred Haise|An oxygen tank burst on the way, and the crew came back round the Moon on 17 April 1970
Venera-7|Venera 7||Soviet Union||The first to send data from the ground of another planet, Venus
Luna-16|Luna 16||Soviet Union||The first robot that brought soil from the Moon
Luna-17|Luna 17|lunokhod 1;lunokhod|Soviet Union||With Lunokhod 1, the first rover on another world
Apollo 14|Apollo 14||United States|Alan Shepard, Stuart Roosa, Edgar Mitchell|The third landing of people on the Moon, back on 9 February 1971
Salyut|Salyut 1|salyut;first space station|Soviet Union||The first space station
Mariner 9|Mariner 9||United States||The first to go into orbit round another planet: Mars, on 14 November 1971
Apollo 15|Apollo 15||United States|David Scott, Alfred Worden, James Irwin|The first car on the Moon, back on 7 August 1971
Pioneer 10|Pioneer 10||United States||The first at Jupiter, on 4 December 1973. Its last signal came on 23 January 2003
Apollo 16|Apollo 16||United States|John Young, Ken Mattingly, Charles Duke|The fifth landing of people on the Moon, back on 27 April 1972
Apollo 17|Apollo 17|last moon landing;last mission to the moon|United States|Eugene Cernan, Ronald Evans, Harrison Schmitt|The last landing of people on the Moon so far, back on 19 December 1972
Pioneer 11|Pioneer 11||United States||At Jupiter on 3 December 1974 and as the first at Saturn on 1 September 1979
Skylab 1|Skylab||United States||The first space station of the United States
Mariner 10|Mariner 10||United States||The first at Mercury, in March 1974
ASTP|Apollo-Soyuz|apollo soyuz;apollo soyuz test project|United States, Soviet Union|Thomas Stafford, Vance Brand, Deke Slayton|The first meeting of spacecraft of two countries
Viking 1|Viking 1|viking|United States||Landed on Mars on 20 July 1976 and worked there until November 1982
Viking 2|Viking 2||United States||Landed on Mars on 3 September 1976 and worked there until April 1980
Voyager 2|Voyager 2||United States||Jupiter on 9 July 1979, Saturn on 25 August 1981, Uranus on 24 January 1986, Neptune on 25 August 1989, outside of the bubble of the Sun since November 2018
Voyager 1|Voyager 1|voyager;farthest spacecraft;farthest space probe|United States||Jupiter on 5 March 1979, Saturn on 12 November 1980, outside of the bubble of the Sun since August 2012. Nothing made by people is farther away
STS-1|STS-1|first space shuttle flight;first space shuttle;first shuttle flight;first space shuttle launch|United States|John Young, Robert Crippen|The first flight of a space shuttle, Columbia
Giotto|Giotto||Europe||Flew past Halley\'s Comet in March 1986
STS-51L|STS-51-L|challenger;challenger disaster;challenger explosion;challenger accident;space shuttle challenger|United States|Dick Scobee, Michael Smith, Ellison Onizuka, Judith Resnik, Ronald McNair, Gregory Jarvis, Christa McAuliffe|The space shuttle Challenger broke apart 73 seconds after its start. All seven died
Mir|Mir|mir space station;space station mir|Soviet Union||A space station that was used until 2001
STS-30|Magellan|magellan spacecraft|United States||Mapped Venus by radar from August 1990 to October 1994
STS-34|Galileo|galileo probe;galileo spacecraft;galileo orbiter|United States||Round Jupiter from December 1995 until it was sent into the planet on 21 September 2003
STS-31|Hubble Space Telescope|hubble;hubble telescope;hst|United States, Europe||The best-known telescope in space, about 500 km above the Earth and still at work
Mars Pathfinder|Mars Pathfinder|pathfinder;sojourner;mars pathfinder and sojourner|United States||Landed on Mars on 4 July 1997 with Sojourner, the first rover there
Cassini|Cassini-Huygens|cassini;huygens;cassini huygens|United States, Europe, Italy||Round Saturn from 2004 until it was sent into the planet on 15 September 2017. Huygens landed on the moon Titan
Zarya|International Space Station|iss;the space station;space station;zarya|United States, Russia, Europe, Japan, Canada||The date is that of its first part, Zarya. People have lived in it without a break since 2 November 2000
STS-93|Chandra|chandra x ray observatory;chandra x-ray observatory|United States||A telescope for X-rays
MER-A|Spirit|spirit rover;mars rover spirit|United States||Landed on Mars on 4 January 2004 and drove for more than six years
MER-B|Opportunity|opportunity rover;oppy;mars rover opportunity|United States||Landed on Mars on 25 January 2004 and drove for more than 14 years
Mars Express|Mars Express||Europe||Round Mars since the end of 2003
STS-107|STS-107|columbia disaster;space shuttle columbia disaster;columbia accident|United States|Rick Husband, William McCool, Michael Anderson, Kalpana Chawla, David Brown, Laurel Clark, Ilan Ramon|The space shuttle Columbia broke apart on its way back on 1 February 2003. All seven died
Shenzhou 5|Shenzhou 5||China|Yang Liwei|The first flight of a Chinese astronaut
Rosetta|Rosetta|philae;rosetta probe;rosetta mission|Europe||Its lander Philae was the first on a comet, 67P, on 12 November 2014
Messenger|MESSENGER|messenger probe;messenger spacecraft|United States||The first in orbit round Mercury, from 18 March 2011 to 30 April 2015
MRO|Mars Reconnaissance Orbiter|mro|United States||Round Mars since 10 March 2006
New Horizons/Star 48|New Horizons|new horizons probe|United States||The first at Pluto, on 14 July 2015
Phoenix|Phoenix|phoenix lander|United States||Landed in the north of Mars on 25 May 2008
Dawn|Dawn|dawn spacecraft|United States||Round the asteroid Vesta and then round the dwarf planet Ceres
Kepler|Kepler|kepler telescope;kepler space telescope|United States||Found thousands of planets of other stars. Its work ended in October 2018
Juno|Juno|juno probe;juno spacecraft|United States||Round Jupiter since 4 July 2016
MSL|Curiosity|curiosity rover;mars science laboratory;mars rover curiosity|United States||Landed on Mars on 6 August 2012
Gaia|Gaia|gaia telescope;gaia spacecraft|Europe||Measured where nearly two thousand million stars are
Hayabusa-2|Hayabusa2|hayabusa 2;hayabusa|Japan||Brought dust from the asteroid Ryugu
OSIRIS-REx|OSIRIS-REx|osiris rex|United States||Took a sample from the asteroid Bennu on 20 October 2020 and dropped it on the Earth on 24 September 2023
TESS|TESS||United States||A telescope that looks for planets of other stars
InSight|InSight|mars insight;insight lander|United States||Landed on Mars on 26 November 2018 and listened to its quakes
Parker Solar Probe|Parker Solar Probe|parker probe;parker|United States||Flies closer to the Sun than anything before it, and is the fastest thing made by people
BepiColombo|BepiColombo||Europe, Japan||Round Mercury since November 2026
Chang\'e-4|Chang\'e 4|chang\'e 4;change 4|China||The first landing on the far side of the Moon
Solar Orbiter|Solar Orbiter||Europe||Takes close pictures of the Sun
Dragon DM-2|Crew Dragon Demo-2|demo 2;crew dragon demo 2;first crew dragon flight|United States|Doug Hurley, Bob Behnken|The first people in orbit with a spacecraft of a company
Tianwen-1|Tianwen-1|tianwen 1;zhurong|China||The first landing of China on Mars, with the rover Zhurong
Mars 2020|Perseverance|perseverance rover;mars 2020;percy;ingenuity;mars rover perseverance;mars helicopter|United States||Landed on Mars on 18 February 2021. Its helicopter Ingenuity made the first flight on another planet on 19 April 2021
Chang\'e-5|Chang\'e 5|change 5|China||Brought soil from the Moon
Tianhe|Tiangong|tiangong space station;chinese space station;china\'s space station|China||The date is that of its first part, Tianhe
Lucy|Lucy|lucy probe;lucy spacecraft|United States||On its way to asteroids near the orbit of Jupiter
DART|DART|dart mission|United States||Hit the small asteroid Dimorphos on 26 September 2022 and changed its orbit
JWST|James Webb Space Telescope|james webb;jwst;webb telescope;webb;james webb telescope|United States, Europe, Canada||The largest telescope in space. It has been at the point L2, 1.5 million km from the Earth, since 24 January 2022
Artemis I|Artemis I|artemis 1;artemis one|United States||Round the Moon without people, back on 11 December 2022
JUICE|JUICE|jupiter icy moons explorer|Europe||It will reach Jupiter in July 2031
Euclid|Euclid|euclid telescope;euclid space telescope|Europe||A telescope that maps far galaxies
Chandrayaan-3|Chandrayaan-3|chandrayaan 3;chandrayaan|India||The first landing near the south of the Moon
Psyche|Psyche|psyche mission;psyche spacecraft|United States||On its way to the asteroid Psyche, where it will be in August 2029
Chang\'e-6|Chang\'e 6|change 6|China||Brought the first soil from the far side of the Moon
Hera|Hera|hera mission|Europe||On its way to the asteroid that DART hit
Europa Clipper|Europa Clipper||United States||It will reach Jupiter in April 2030 and look at the moon Europa
Artemis II|Artemis II|artemis 2;artemis two|United States, Canada|Reid Wiseman, Victor Glover, Christina Koch, Jeremy Hansen|The first people who flew round the Moon since 1972, back on 10 April 2026
Roman Space Telescope|Roman Space Telescope|nancy grace roman space telescope;roman telescope|United States||A telescope that sees a hundred times as much of the sky at once as Hubble"""
MON="Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec".split(); rows=[]
ROC={"Sputnik 8K71PS":"Sputnik","Jupiter C":"Juno I","Vostok-L 8K72":"Vostok-L","Vostok 8K72":"Vostok","Voskhod 11A57":"Voskhod"}
for l in M.split("\n"):
    k,n,al,land,crew,what=l.replace("\\'","'").split("|")
    hit=[r for r in R if r[7].strip()==k] or [r for r in R if r[7].strip().startswith(k) or k in r[7]]
    AT={"STS-1":"1981 Apr 12","STS-51L":"1986 Jan 28","STS-30":"1989 May  4","STS-34":"1989 Oct 18","STS-31":"1990 Apr 24","STS-93":"1999 Jul 23","STS-107":"2003 Jan 16","Mars Pathfinder":"1996 Dec  4","InSight":"2018 May  5","DART":"2021 Nov 24"}
    if k in AT: hit=[r for r in R if r[2].startswith(AT[k]) and (r[3].startswith("Space Sh") or not k.startswith("STS"))]
    if not hit: print("NOT",k); continue
    r=hit[0]; y,m,d=r[2].split()[:3]
    if len(hit)>1: print("many",k,[(x[2][:11],x[7]) for x in hit][:3])
    rows.append([n,"|".join([a for a in al.split(";") if a]+([k.lower()] if k.lower()!=n.lower() and len(k)>3 and "/" not in k and "Horiz" not in k and n not in("Vostok 1",) else [])),land,f"{y}-{MON.index(m)+1:02}-{int(d):02}",ROC.get(r[3].strip(),re.sub(r" (8K|11A)\S+$","",r[3].strip())),crew,what])
rows.sort(key=lambda r:r[3]); save("missions.txt","Missions: launch and rocket of the General Catalog of Artificial Space Objects (J. McDowell, CC BY 4.0), what they did and crews of the mission pages of NASA (public domain), 25 December 2026",rows)
for r in rows: print(r[0],r[3],r[4],sep=" ; ",end=" / ")
B=r"""Sun|the sun|yellow dwarf star, spectral type G2 V|diameter=1391400 km;mass=1.988e30 kg;surface temperature=5772 K;temperature in the middle=15000000 degC;age=4600000000 yr;distance from the middle of the Milky Way=26000 ly;time for one round about it=230000000 yr;Earths that would fill it=1300000;Earths that weigh as much=333000
Milky Way|milky way galaxy;our galaxy;the galaxy|spiral galaxy, the one we live in|diameter=100000 ly;stars="more than 100 billion";distance of the Sun from the middle=26000 ly;time in which the Sun goes round once=230000000 yr
Pluto|planet pluto;dwarf planet pluto|dwarf planet since 2006, before that called the ninth planet|diameter=2377 km;mean distance from the Sun=39 au;period=248 yr;length of a day=153 h;moons=5;discovered="1930 by Clyde Tombaugh"
Eris|dwarf planet eris|dwarf planet beyond Pluto|diameter=2400 km;mean distance from the Sun=68 au;period=557 yr;moons=1;discovered="January 2005"
Haumea|dwarf planet haumea|dwarf planet beyond Neptune, long as an egg|diameter=1740 km;mean distance from the Sun=43 au;period=285 yr;moons=2
Makemake|dwarf planet makemake|dwarf planet beyond Pluto|diameter=1430 km;mean distance from the Sun=45.8 au;period=305 yr;moons=1"""
save("others.txt","Bodies of their own kind: NASA science.nasa.gov, facts on the Sun, Pluto, Eris, Haumea and Makemake, and imagine.gsfc.nasa.gov on the Milky Way, 25 December 2026 (public domain); radius and temperature of the Sun: IAU 2015 Resolution B3",[[a,b.replace(";","|"),c,d] for a,b,c,d in (l.split("|") for l in B.split("\n"))])
# Names in the pictures are those of the table of stars, and no others
st={r.split("\t")[0] for r in open(O+"stars.txt").read().split("\n")[1:]}|{"Alpha Centauri"}
FIX={"Shedar":"Schedar"}; import re as _re; gone=set()
def nm(m):
    n=FIX.get(m[1].replace("_"," "),m[1].replace("_"," "))
    if n not in st: gone.add(n); return ""
    return ","+n.replace(" ","_")
t=open(O+"figures.txt").read().split("\n"); t=t[:1]+[_re.sub(r"(?<=\d),([A-Z][^ \t]*)",nm,l) for l in t[1:]]
open(O+"figures.txt","w").write("\n".join(t)); print("names dropped",sorted(gone))
# One star, one row: the two parts of Alpha Centauri are said with it
t=open(O+"stars.txt").read().split("\n"); open(O+"stars.txt","w").write("\n".join(l for l in t if l.split("\t")[0] not in("Rigil Kentaurus","Toliman")))
# Names that people use but the IAU has not taken up
t=open(O+"constellations.txt").read()
for a,b in {"Navi":"Gamma Cassiopeiae","Labr":"Delta Crateris","Persian":"Alpha Indi","Men":"Alpha Lupi","Mizan":"Beta Trianguli","Regor":"Gamma Velorum"}.items(): assert "\t"+a+"\t" in t; t=t.replace("\t"+a+"\t","\t"+b+"\t")
open(O+"constellations.txt","w").write(t)
# JPL's mean elements count a turn from the moving nearest point; people mean the turn against the stars, which NASA's fact sheets have
t=open(O+"moons.txt").read().split("\n"); cur={l.split("\t")[0]:l.split("\t") for l in t[1:] if l}; put=0
for f in("joviansatfact","saturniansatfact","uraniansatfact","neptuniansatfact"):
    x=[a.strip() for a in html.unescape(re.sub(r"<[^>]+>"," ",open(D+f"fs_{f}.html",errors="ignore").read())).split("\n") if a.strip()]
    for n,c in cur.items():
        for i,a in enumerate(x):
            if re.match(n+r"\b",a) and i+3<len(x):
                try: s=float(x[i+1].replace(",","").strip("*")); q=float(re.sub("[^0-9.]","",x[i+3]))
                except ValueError: continue
                if s>50 and abs(s*1000/float(c[5])-1)<.05: c[6]=g(q,5); put+=1
print("periods of the fact sheets",put)
t[0]=t[0].replace("time for one turn, discovery","discovery").replace(". Known moons then",", time for one turn of NASA's Planetary Satellite Fact Sheets. Known moons then")
open(O+"moons.txt","w").write("\n".join([t[0]]+["\t".join(cur[l.split("\t")[0]]) for l in t[1:] if l])+"\n")
# Phobos and Deimos stand in a table of another form, marsfact.html: 0.31891 and 1.26244 days
t=open(O+"moons.txt").read(); t=re.sub(r"(?m)^((?:Phobos)\t(?:[^\t]*\t){5})[\d.]+",r"\g<1>0.3189",t); t=re.sub(r"(?m)^((?:Deimos)\t(?:[^\t]*\t){5})[\d.]+",r"\g<1>1.2624",t); open(O+"moons.txt","w").write(t)
t=open(O+"exoplanets.txt").read(); assert "\nGAT 1370 b\t" in t
open(O+"exoplanets.txt","w").write(t.replace("\nGAT 1370 ","\nTeegarden's Star "))
# A second witness for the planets of other stars: the Encyclopaedia of Exoplanetary Systems (exoplanet.eu, eu.csv). None of
# its figures is taken; where the two are far apart, the figure is left out, for one of them is wrong and nobody here knows which.
GEN={'cancri':'cnc','aquarii':'aqr','leonis':'leo','virginis':'vir','ursae minoris':'umi','ursae majoris':'uma','eridani':'eri','ceti':'cet','cygni':'cyg','pegasi':'peg','andromedae':'and','draconis':'dra','bootis':'boo','coronae borealis':'crb','herculis':'her','tauri':'tau','pictoris':'pic','mensae':'men','arae':'ara','librae':'lib','capricorni':'cap','gliese':'gj','gl ':'gj ','fomalhaut':'fomalhaut','reticuli':'ret','octantis':'oct','piscium':'psc','sagittae':'sge','serpentis':'ser','ophiuchi':'oph','scorpii':'sco','hydrae':'hya','horologii':'hor','indi':'ind','canis majoris':'cma','geminorum':'gem','lupi':'lup','lyncis':'lyn','persei':'per','2mass':'2m','j0':'0','j1':'1','j2':'2','proxima centauri':'proxima cen','epsilon':'eps','upsilon':'ups','lambda':'lam','kappa':'kap','alpha':'alf','omega':'ome','gamma':'gam','beta':'bet','omicron':'omi','theta':'tet','eta':'eta',"star":''}
def letters(n):
    n=n.lower()
    for a,b in GEN.items(): n=n.replace(a,b)
    return re.sub("[^a-z0-9]","",n)
EU={}
for r in csv.DictReader(open(D+"eu.csv",encoding="utf-8")):
    last=r["name"].rsplit(" ",1)[-1]
    for a in [r["name"]]+r["alternate_names"].split(",")+([a+" "+last for a in r["star_alternate_names"].split(",") if a.strip()] if len(last)==1 else []):
        if a.strip(): EU.setdefault(letters(a),r)
num=lambda x: float(x) if re.fullmatch(r"[\d.eE+-]+",x or "") and float(x) else None
t=open(O+"exoplanets.txt").read().split("\n"); out=collections.Counter(); left=[]
for i,l in enumerate(t[1:],1):
    if not l: continue
    c=(l.split("\t")+[""]*11)[:11]; n=c[0]
    r=EU.get(letters(n)) or EU.get(letters(re.sub(r" A? ?([b-z])$",r" \1",n))) or EU.get(letters(re.sub(r" ([b-z])$",r" A \1",n)))
    if not r: out["not in the other catalogue"]+=1; continue
    for k,v,far_ in((1,(num(r["mass"]) or num(r["mass_sini"]) or 0)*317.83,1.5),(2,(num(r["radius"]) or 0)*11.209,1.3),(3,num(r["orbital_period"]),1.02),(4,num(r["semi_major_axis"]),1.2),(8,(num(r["star_distance"]) or 0)*3.261564,1.2)):
        if num(c[k]) and v and max(num(c[k])/v,v/num(c[k]))>far_: out[k]+=1; left.append((n,k,c[k],round(v,4))); c[k]=""
    if c[6] and r["discovered"] and abs(int(c[6])-int(r["discovered"][:4]))>1: out["year"]+=1; c[6]=""
    t[i]="\t".join(c).rstrip("\t")
print("planets, left out by column",out)
t[0]=t[0].split(". A mass, ")[0]+". A mass, radius, period, distance or year far from that of exoplanet.eu (25 December 2026) is left out"
open(O+"exoplanets.txt","w").write("\n".join(t))

# The list of names as it is today, on the page of the working group (exopla.net/star-names/modern-iau-star-names, exopla.html).
# It has the light of both where a star is double; that is what the eye sees. Stars that change by themselves keep their old
# figure, and so does Alrescha, whose new one is a whole magnitude away from that of all other lists. Hipparcos (van Leeuwen 2007, I/311/hip2 of
# VizieR, hip.csv) is the second witness of the distances.
page=[[re.sub(r"\s+"," ",html.unescape(re.sub("<[^>]+>","",c))).strip() for c in re.findall(r"<t[hd][^>]*>(.*?)</t[hd]>",r,re.S)] for r in re.findall(r"<tr.*?</tr>",open(D+"exopla.html",encoding="utf-8").read(),re.S)]
now={r[0]:r for r in page if len(r)>15}
t=[(l.split("\t")+[""]*10)[:10] for l in open(O+"stars.txt").read().rstrip("\n").split("\n")]
FAR={"Adhara":("405",""),"Alnitak":(None,"Its distance is hard to measure: Hipparcos found about 740 light years, a later measurement about 1,300"),"Shaula":(None,"Its distance is hard to measure: Hipparcos found about 570 light years, the orbits of its stars give 365"),"Thuban":(None,"The star of the north when the pyramids were built. Hipparcos had put it at 303 light years")}
for c in t[1:]:
    r=now.get(c[0])
    if r:
        assert r[6]==c[2],(c,r)
        if re.fullmatch(r"-?[\d.]+",r[15]) and float(c[3])-float(r[15])>.15 and c[0] not in("Antares","Rasalgethi","La Superba","Mekbuda","Sheliak","Alrescha"): print("double",c[0],c[3],r[15]); c[3]=f"{float(r[15]):.2f}"
    if c[0] in FAR: c[4]=FAR[c[0]][0] or c[4]; c[9]=FAR[c[0]][1] or c[9]
    if c[0]=="Mu Cephei": c[1]="garnet star"
t[0][0]=t[0][0].replace("(CC BY); distance","(CC BY), compared with the list of 25 December 2026; distance")
open(O+"stars.txt","w").write("\n".join("\t".join(c).rstrip("\t") for c in t)+"\n")
# One table for the page to fetch: src/things.rs takes it apart again
open(O+"things.txt","w").write("\n".join(open(O+n+".txt").read() for n in ("stars","deep","moons","small","others")))
for n in ("stars","deep","moons","small","others"): os.remove(O+n+".txt")

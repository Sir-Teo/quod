# Makes src/things.names (names, read at once) and src/things.txt (figures, a pack): buildings, towers, monuments, bridges, dams,
# tunnels, canals, ships and aircraft; and src/tongues.txt, how many people speak a language.
#   python3 -I things.py <folder with the downloads> <src>
# things.jsonl, labels.jsonl: Wikidata, by fetch.py (CC0 1.0). ti.json, lang.json: Unicode CLDR 49 (Unicode License v3).
import collections, json, re, sys
dl, out = sys.argv[1:3]
def lines(n): return [json.loads(l) for l in open(f'{dl}/{n}.jsonl', encoding='utf8')]
O = {}
for o in lines('things'): O[o['q']] = o
iso = {o['q']: next((x['v'] for x in o['c'].get('P297', [])), '') for o in lines('labels')}
iso.update({'Q29999': 'NL', 'Q756617': 'DK', 'Q148': 'CN', 'Q30': 'US', 'Q145': 'GB', 'Q183': 'DE'})
UNIT = {'Q11573': 1, 'Q3710': 0.3048, 'Q828224': 1000, 'Q174728': 0.01, 'Q253276': 1609.344, 'Q218593': 0.0254}
# Kind, then item and the name by which people ask, with other names behind it. h, l, s, tip, f, o, w, ...: a figure that takes the
# place of the one in Wikidata, or 0 to leave it out. Those were compared with the articles of the English Wikipedia on
# 2026-12-25, and stand here because the item has the figure of a part, of another year or a slip.
LIST = '''
b Q12495 Burj Khalifa|burj dubai f=163
b Q7969454 Merdeka 118|merdeka tower tip=0
b Q18547 Shanghai Tower
b Q18712428 Makkah Clock Royal Tower|makkah clock tower|abraj al bait|abraj al-bait|mecca clock tower
b Q1077308 Ping An Finance Centre|ping an finance center
b Q494895 Lotte World Tower o=2017-04-03 tip=0
b Q11245 One World Trade Center|freedom tower|1 world trade center|1 wtc
b Q168575 Guangzhou CTF Finance Centre|ctf finance centre
b Q10939987 Tianjin CTF Finance Centre
b Q197833 CITIC Tower|china zun h=527.7 f=109 o=2018
b Q83101 Taipei 101 o=2004-12-31
b Q80852 Shanghai World Financial Center|swfc tip=0
b Q317034 International Commerce Centre|icc hong kong
b Q143235 Wuhan Greenland Center
b Q2631701 Central Park Tower
b Q4255374 Lakhta Center|lakhta centre|gazprom tower f=87 o=0
b Q18640924 Landmark 81 h=461.2
b Q83063 Petronas Towers|petronas twin towers|twin towers of kuala lumpur h=451.9 tip=0 o=1999-08-31
b Q382121 Zifeng Tower tip=0
b Q617082 Suzhou IFS
b Q27670200 The Exchange 106|exchange 106|trx tower tip=0
b Q29294 Willis Tower|sears tower h=442.1 f=108 o=1973 n=110 floors by the count of its owners, who take the roof along
b Q1470046 Kingkey 100|kk100 h=441.8
b Q1043438 Guangzhou International Finance Center h=438.6
b Q2631268 111 West 57th Street|steinway tower f=0
b Q18398409 One Vanderbilt o=2020 f=0
b Q233940 432 Park Avenue
b - 270 Park Avenue|jpmorgan chase building|jp morgan chase building h=423 f=60 o=2025-10-21 c=US
b Q1165269 Marina 101
b Q546221 Trump International Hotel and Tower|trump tower chicago
b Q80813 Jin Mao Tower tip=0
b Q19492 Princess Tower h=413.4
b Q557933 Al Hamra Tower
b Q15246 Two International Finance Centre|2 ifc|two ifc h=412 f=88 o=2003
b Q15264266 30 Hudson Yards
b Q102281065 Iconic Tower
b Q216264 23 Marina
b Q9188 Empire State Building h=381 tip=443.2 f=102 o=1931-05-01
b Q94193 Federation Tower f=0 o=0
b Q214855 Bank of China Tower f=72
b Q328505 Bank of America Tower
b Q19817578 St. Regis Chicago f=0
b Q845182 Emirates Office Tower
b Q271695 Aon Center Chicago|aon center
b Q217727 875 North Michigan Avenue|john hancock center|hancock tower chicago|hancock center f=100
b Q59483 Mercury City Tower
b Q2582539 Wilshire Grand Center|wilshire grand h=335.3 f=73 o=2017
b Q14684154 Salesforce Tower
b Q97189958 Azabudai Hills Mori JP Tower|azabudai hills h=325.2 f=64 o=2023
b Q125846 Q1|q1 tower
b Q62939 Burj Al Arab f=56
b Q11274 Chrysler Building h=318.9 tip=0 o=1930-05-27
b Q192680 New York Times Building tip=0 f=52
b Q4823550 Australia 108
b Q1640197 King Power Mahanakhon|mahanakhon
b Q28320872 Varso Tower|varso
b Q18536 The Shard|shard h=309.6 f=72 o=2013-02-01
b Q935919 JPMorgan Chase Tower
b Q804055 Baiyoke Tower II
b Q656743 Kingdom Centre|kingdom tower riyadh
b Q906170 Gran Torre Santiago|costanera center h=300 f=62 o=2013
b Q16318627 Abeno Harukas
b Q1052475 First Canadian Place
b Q587108 Yokohama Landmark Tower
b Q216865 Transamerica Pyramid
b Q151765 Commerzbank Tower h=259 tip=300.1 o=1997
b Q680614 30 Rockefeller Plaza|rockefeller center|comcast building|top of the rock
b Q156198 Messeturm|messe tower
b Q953610 Torre de Cristal
b Q3433389 Torre Reforma h=246 f=57
b Q111973 Tokyo Metropolitan Government Building
b Q217652 Woolworth Building f=55
b Q503477 One Canada Square|canary wharf tower
b Q24885196 Azrieli Sarona Tower
b Q167566 Palace of Culture and Science
b Q25212569 The Leonardo
b Q323767 Tour Montparnasse|montparnasse tower
b Q206435 Turning Torso o=2005-08-27
b Q191161 30 St Mary Axe|the gherkin|gherkin
b Q1034660 Capital Gate
b Q336246 Torre Glòries|torre agbar|agbar tower
b Q220728 Flatiron Building o=1902
b Q35525 White House|the white house f=0
b Q11208 Pentagon Building|the pentagon f=0 o=1943-01-15
t Q243 Eiffel Tower|tour eiffel h=330 o=1889-03-31 tip=0 f=0
t Q57965 Tokyo Skytree|skytree f=0
t Q168400 Canton Tower|guangzhou tower f=0
t Q134883 CN Tower f=0
t Q181324 Ostankino Tower
t Q223207 Oriental Pearl Tower o=0
t Q622796 Milad Tower f=0
t Q745016 Kuala Lumpur Tower|kl tower|menara kl f=0
t Q1353260 Tianjin Radio and Television Tower
t Q190377 Central Radio and Television Tower
t Q1369185 Kyiv TV Tower
t Q151356 Berlin TV Tower|fernsehturm|fernsehturm berlin|berliner fernsehturm|berlin television tower f=0
t Q183536 Tokyo Tower h=333 f=0 o=1958-12-23
t Q1568304 Macau Tower
t Q701496 Europaturm|europe tower frankfurt o=1979
t Q722125 Sky Tower|sky tower auckland f=0
t Q827268 Sydney Tower|centrepoint tower h=309 f=0 o=1981-09-25
t Q845846 The Strat|stratosphere tower|the stratosphere h=350.2 f=0 o=1996-04-30
t Q737602 Aspire Tower f=0
t Q599148 Olympic Tower Munich|olympiaturm h=291 f=0
t Q1147977 Torre de Collserola|collserola tower f=0
t Q686544 Danube Tower|donauturm
t Q69134 N Seoul Tower|seoul tower|namsan tower
t Q14058 Stuttgart TV Tower|fernsehturm stuttgart
t Q1413217 Žižkov Television Tower
t Q969215 Euromast o=1960
t Q5317 Space Needle|seattle space needle f=0
t Q541846 Spinnaker Tower f=0
t Q880905 Blackpool Tower
t Q41225 Big Ben|elizabeth tower o=1859
k Q1120886 KVLY-TV mast|kvly mast h=605
m Q37200 Great Pyramid of Giza|great pyramid|pyramid of khufu|pyramid of cheops|cheops pyramid h=137.5 o=0 n=146.7 m when it was built
m Q208358 Pyramid of Khafre h=136.4 o=0 n=143.5 m when it was built
m Q238623 Pyramid of Menkaure h=61 l=0 o=0
m Q192418 Pyramid of Djoser|step pyramid h=60 l=0 o=0
m Q29238 Pyramid of the Sun
m Q9141 Taj Mahal o=1653
m Q10285 Colosseum|coliseum|the colosseum l=187 o=80
m Q12506 Hagia Sophia|ayasofya o=537
m Q10288 Parthenon l=69.5 h=13.72 o=0
m Q2981 Notre-Dame de Paris|notre dame|notre-dame|notre dame cathedral h=69 l=127 o=0 n=the towers; the spire is 96 m high
m Q39054 Leaning Tower of Pisa|tower of pisa o=0
m Q48435 Sagrada Família|sagrada familia o=0
m Q45178 Sydney Opera House o=1973-10-20
m Q43244 Lighthouse of Alexandria|pharos of alexandria|pharos h=0
m Q4152 Neuschwanstein Castle|neuschwanstein o=0
m Q80541 Blue Mosque|sultan ahmed mosque l=0 h=43 o=1616 n=the dome; the minarets are 64 m high
m Q64436 Arc de Triomphe l=0 o=1836-07-29
m Q82425 Brandenburg Gate|brandenburger tor o=1791-08-06
m Q4176 Cologne Cathedral|kölner dom h=157 o=1880-10-15
m Q99309 Pantheon l=0 n=inside, up to the top of the dome
m Q18068 Milan Cathedral|duomo di milano|duomo of milan o=0
m Q54109 United States Capitol|us capitol|capitol building l=0 o=0
m Q151897 Reichstag Building|the reichstag|reichstag o=1894
m Q191739 Florence Cathedral|duomo of florence|florence duomo o=0
m Q178114 Washington Monument o=1888-10-09
m Q44562 Ulm Minster|ulmer münster h=161.53 tip=0 o=0
m Q745460 Strasbourg Cathedral|cathedral of our lady of strasbourg o=0
m Q476516 Rouen Cathedral l=0 o=0
m Q390169 Lincoln Cathedral l=0 o=0
m Q271466 Hallgrímskirkja|hallgrimskirkja o=1986-10-26
m Q673223 Elbphilharmonie o=2017-01-11
m Q2027162 Gateway Arch|gateway arch in st louis|st louis arch o=1967-06-10
m Q201902 Mole Antonelliana o=1889
m Q180901 Atomium o=1958-04-17
m Q215003 Belém Tower|belem tower|torre de belem o=0
m Q185382 Trevi Fountain
s Q7604504 Statue of Unity h=182
s Q924174 Spring Temple Buddha h=128
s Q1809404 Laykyun Sekkya|laykyun sekkya buddha h=115.8
s Q542324 Ushiku Daibutsu|ushiku buddha h=100 n=without its base of 10 m and the lotus of 10 m
s Q1601986 The Motherland Calls|motherland calls h=85
s Q2976528 Guanyin of Nanshan h=78
s Q9202 Statue of Liberty|lady liberty h=46 o=1886 n=from the feet to the torch; with the base it is 93 m
s Q79961 Christ the Redeemer|cristo redentor h=30 o=1931-10-12 n=without its base of 8 m
s Q41553 Colossus of Rhodes h=33 o=0
s Q130958 Great Sphinx of Giza|the sphinx|sphinx|great sphinx h=20.2 l=73.5 o=0
s Q1325290 Angel of the North o=1998-02-15
s Q470763 African Renaissance Monument h=0
s Q179900 Michelangelo's David|david by michelangelo|statue of david h=5.17 o=1504
s Q214619 Little Mermaid statue|the little mermaid statue h=1.25 o=1913
s Q152072 Manneken Pis h=0.555 o=0
w Q40132250 Ain Dubai
w Q892103 High Roller|high roller las vegas
w Q752407 Singapore Flyer o=2008-04-15
w Q160659 London Eye|millennium wheel o=2000
w Q697578 Wiener Riesenrad|riesenrad|vienna ferris wheel
r Q595768 Danyang–Kunshan Grand Bridge|danyang kunshan bridge|danyang-kunshan bridge|danyang–kunshan bridge s=0
r Q1191515 Hong Kong–Zhuhai–Macau Bridge|hong kong zhuhai macau bridge|hong kong macau bridge h=0 s=0 n=bridges, islands and a tunnel together
r Q1132510 Lake Pontchartrain Causeway|pontchartrain causeway o=1956-08-30
r Q497367 Jiaozhou Bay Bridge|qingdao bridge
r Q827735 King Fahd Causeway o=1986-11-26
r Q213962 Great Belt Link|great belt bridge|storebælt bridge n=two bridges and a tunnel together
r Q1070563 Chesapeake Bay Bridge–Tunnel|chesapeake bay bridge tunnel h=0
r Q2652980 Crimean Bridge|kerch bridge l=19000 h=0
r Q1155649 Penang Bridge o=1985-09-14
r Q1367127 Rio–Niterói Bridge|rio niteroi bridge
r Q865076 Confederation Bridge
r Q233737 Vasco da Gama Bridge
r Q2164354 Seven Mile Bridge
r Q12568 Mackinac Bridge
r Q297871 Øresund Bridge|oresund bridge n=the bridge alone; a tunnel follows it
r Q771404 San Francisco–Oakland Bay Bridge|bay bridge|oakland bay bridge s=0
r Q7123825 Padma Bridge
r Q7784788 Yavuz Sultan Selim Bridge|third bosphorus bridge
r Q8077503 1915 Çanakkale Bridge|canakkale bridge|dardanelles bridge
r Q184213 Akashi Kaikyō Bridge|akashi kaikyo bridge|pearl bridge s=1991
r Q44440 Golden Gate Bridge|golden gate l=2737 h=227.4 o=1937-05-27
r Q125673 Verrazzano-Narrows Bridge|verrazano bridge|verrazano narrows bridge|verrazzano bridge o=1964-11-21
r Q83125 Tower Bridge s=61 o=1894-06-30
r Q125006 Brooklyn Bridge s=486.3
r Q130206 London Bridge h=0 o=1973
r Q54495 Sydney Harbour Bridge|harbour bridge
r Q204871 Charles Bridge|karlův most o=0 s=0 h=0
r Q4484 Bosphorus Bridge|15 july martyrs bridge|first bosphorus bridge l=1560 h=165
r Q369967 Fatih Sultan Mehmet Bridge|second bosphorus bridge h=0
r Q275 Forth Bridge|firth of forth bridge
r Q933000 Forth Road Bridge h=0
r Q8564816 Queensferry Crossing
r Q52505 Rialto Bridge h=0 o=1591
r Q208633 Ponte Vecchio o=1345
r Q125821 George Washington Bridge o=1931-10-25
r Q125050 Manhattan Bridge
r Q209710 Russky Bridge o=2012
r Q504710 Pont de Normandie|normandy bridge
r Q1141014 Humber Bridge
r Q721152 25 de Abril Bridge|25th of april bridge|ponte 25 de abril
r Q16396 Tsing Ma Bridge
r Q1046736 Rainbow Bridge Tokyo|tokyo rainbow bridge
r Q117857889 Huajiang Canyon Bridge|huajiang grand canyon bridge o=2025-09-28
r Q226035 Tacoma Narrows Bridge|tacoma bridge o=2007 n=the bridge of 2007 beside that of 1950; the first one fell on 7 November 1940
r Q1850537 Severn Bridge
r Q162170 Clifton Suspension Bridge h=0
r Q27925184 Zhangjiajie Glass Bridge|glass bridge in china|glass bridge s=0
r Q18109819 Duge Bridge|beipanjiang bridge
r Q25338950 Osmangazi Bridge
r Q1110979 Sidu River Bridge
r Q314515 Hardanger Bridge
r Q568902 Sutong Bridge|sutong yangtze river bridge l=0
r Q317323 Victoria Falls Bridge
r Q1343672 Xihoumen Bridge
r Q498235 Yi Sun-sin Bridge
r Q1982908 New River Gorge Bridge
r Q1846516 Royal Gorge Bridge
r Q5266001 Gordie Howe International Bridge|gordie howe bridge
r Q11124688 Yangsigang Bridge|yangsigang yangtze river bridge
r Q99236 Millau Viaduct|millau bridge o=2004-12-14
r Q189764 Pont du Gard l=275 h=48 o=0
d Q12514 Three Gorges Dam h=181 l=2335 o=2003
d Q38891 Aswan High Dam|aswan dam h=111 l=3830 o=1970
d Q172822 Hoover Dam|boulder dam h=221.4 l=379 o=1936
d Q244169 Itaipu Dam|itaipu h=196 l=7919 o=1984
d Q1542454 Grand Ethiopian Renaissance Dam|gerd|renaissance dam h=0 o=2025
d Q913334 Nurek Dam|norak dam h=300 l=700 o=0
d Q1282314 Akosombo Dam o=1965
d Q930391 Grand Coulee Dam h=168 l=1592 o=1942
d Q1367609 Kariba Dam o=1959
d Q1551258 Tarbela Dam h=143 l=2743 o=1976
d Q474551 Sayano-Shushenskaya Dam h=242 l=1066 o=0
d Q162887 Enguri Dam|inguri dam h=271.5 o=1978
d Q143529 Guri Dam|simon bolivar dam h=162 l=7426 o=1978
d Q753776 Atatürk Dam|ataturk dam o=1992
d Q1425594 Oroville Dam h=235 l=2109 o=1968-05-04
d Q1530724 Glen Canyon Dam o=0
d Q83436 Bhakra Dam o=0
d Q22335 Vajont Dam h=262 l=160 o=0
d Q69091 Tehri Dam h=260.5 l=575 o=2006
d Q488033 Jinping-I Dam|jinping dam|jinping i dam h=305 l=568.6 o=2013
d Q915359 Xiluodu Dam h=285.5 l=700 o=2013
d Q803757 Baihetan Dam h=289 o=2021
d Q83532 Xiaowan Dam h=292 l=902 o=2010
d Q675009 Grande Dixence Dam|grande dixence o=1961
d Q378432 Kölnbrein Dam|kolnbrein dam h=200 l=626 o=1977
d Q595245 Mauvoisin Dam h=250 l=520 o=1957
d Q8062008 Yusufeli Dam h=270
d - Shuangjiangkou Dam h=312 o=2026 c=CN
d - Lianghekou Dam h=295 o=2021 c=CN
d Q27975180 Daniel-Johnson Dam|manic-5|manic 5 o=0
d Q240960 Afsluitdijk o=1932
u Q193002 Gotthard Base Tunnel o=2016-06-01
u Q99250 Seikan Tunnel
u Q10257 Channel Tunnel|chunnel|eurotunnel|english channel tunnel
u Q20445483 Yulhyeon Tunnel
u Q660310 Lötschberg Base Tunnel|lotschberg base tunnel
u Q681016 Guadarrama Tunnel
u Q383972 Iwate-Ichinohe Tunnel
u Q303563 Lærdal Tunnel|laerdal tunnel|lærdalstunnelen
u Q599515 Simplon Tunnel
u Q668000 Vereina Tunnel
u Q197883 Zhongnanshan Tunnel
u Q684927 Gotthard Road Tunnel
u Q666767 Ceneri Base Tunnel
u Q688618 Gotthard Rail Tunnel|gotthard railway tunnel|old gotthard tunnel o=1882
u Q20751227 Ryfylke Tunnel|ryfast
u Q669602 Arlberg Road Tunnel|arlberg tunnel
u Q309891 Hsuehshan Tunnel
u Q1968580 Fréjus Road Tunnel|frejus road tunnel|frejus tunnel
u Q323310 Mont Blanc Tunnel
u Q7359842 Atal Tunnel|rohtang tunnel l=0
u Q684130 Karawanks Tunnel
u Q5411040 Eurasia Tunnel
u Q137728 Tokyo Bay Aqua-Line|aqua line n=a tunnel and a bridge together
u Q125753 Holland Tunnel l=2608.5 o=1927-11-13
u Q125805 Lincoln Tunnel o=1937-12-22
u Q1190691 Thames Tunnel l=396
u Q444771 Koralm Tunnel o=2025
u Q697347 Brenner Base Tunnel l=64000 o=0 n=It is still being built
u Q18541 Fehmarnbelt Tunnel|fehmarn belt tunnel|fehmarn belt fixed link o=0 n=It is still being built
u Q1365717 Semmering Base Tunnel o=0 n=It is still being built
c Q899 Suez Canal
c Q7350 Panama Canal
c Q144825 Kiel Canal|nord-ostsee-kanal o=1895
c Q182873 Corinth Canal
y Q58767 Trans-Siberian Railway|trans siberian|transsib|trans-siberian railroad o=0
p Q25173 Titanic|rms titanic|the titanic x=1912-04-15 v=1912-04-10
p Q321007 RMS Olympic|olympic ship
p Q215692 HMHS Britannic|britannic
p Q187425 RMS Lusitania|lusitania
p Q150857 Bismarck|battleship bismarck l=251 v=0
p Q153370 Tirpitz|battleship tirpitz
p Q215010 Yamato|battleship yamato x=1945-04-07
p Q1127368 Musashi|battleship musashi x=1944-10-24
p Q272560 USS Missouri
p Q506022 USS Arizona
p Q220239 HMS Hood
p Q213958 HMS Victory l=69.34
p Q219821 Vasa|the vasa|vasa ship x=1628-08-10
p Q544894 Mary Rose|the mary rose
p Q35926 HMS Beagle|the beagle
p Q312224 HMS Endeavour x=0
p Q900379 HMS Bounty
p Q187093 Mayflower|the mayflower
p Q107900 Santa María|santa maria ship l=0 g=0
p Q171255 Cutty Sark
p Q944436 USS Constitution|old ironsides
p Q733293 SS Great Eastern|great eastern g=1858-01-31
p Q911858 Endurance|the endurance|shackleton's endurance g=1912-12-17
p Q110283 Fram|the fram
p Q168713 Cruiser Aurora
p Q304703 SS Normandie|normandie ship
p Q752939 RMS Queen Mary|queen mary v=0
p Q533218 RMS Queen Elizabeth
p Q1244204 Queen Elizabeth 2|qe2
p Q191888 Queen Mary 2|qm2 v=2004-01-12
p Q493798 SS Andrea Doria|andrea doria
p Q155014 Wilhelm Gustloff|mv wilhelm gustloff x=1945-01-30
p Q828458 MS Estonia|estonia ferry|estonia ship x=1994-09-28
p Q190542 Costa Concordia g=2005-09-02
p Q1286267 SS Edmund Fitzgerald|edmund fitzgerald
p Q335541 Exxon Valdez
p Q2554 Seawise Giant|knock nevis|jahre viking x=0
p Q104378621 Ever Given
p Q204342 USS Enterprise
p Q463161 USS Nimitz
p Q1351895 USS Gerald R. Ford|gerald r. ford|uss ford
p Q827360 USS Nautilus
p Q2992278 Moskva|cruiser moskva
p Q192381 Oasis of the Seas l=360
p Q83257 Allure of the Seas l=362
p Q30125043 Symphony of the Seas
p Q101936512 Wonder of the Seas
p Q111169252 Icon of the Seas
p Q123134298 Star of the Seas
a Q5830 Airbus A380|a380
a Q179 Boeing 747|747|jumbo jet|jumbo l=0 h=0 w=0
a Q6387 Boeing 737|737 l=0 h=0 w=0
a Q6394 Boeing 707|707
a Q6409 Boeing 727|727
a Q6418 Boeing 757|757
a Q6423 Boeing 767|767
a Q6425 Boeing 777|777|triple seven
a Q6428 Boeing 787|787|dreamliner|boeing 787 dreamliner l=0 h=0 w=0
a Q6475 Airbus A320|a320|airbus a320 family l=37.57 h=11.76 w=0
a Q3317803 Airbus A319|a319
a Q3278675 Airbus A321|a321
a Q6478 Airbus A330|a330 l=0
a Q6481 Airbus A340|a340 l=0 h=0 w=0
a Q6484 Airbus A350|a350
a Q6437 Airbus A300|a300
a Q426074 Airbus A220|a220
a Q6505 Concorde|the concorde
a Q188513 Tupolev Tu-144|tu-144
a Q178351 Antonov An-225|an-225|antonov an-225 mriya|mriya|antonov 225
a Q193487 Antonov An-124|an-124
a Q207700 Antonov An-2|an-2
a Q667443 Hughes H-4 Hercules|spruce goose
a Q7429738 Stratolaunch|scaled composites stratolaunch v=0
a Q688605 Wright Flyer|flyer i|wright brothers' plane
a Q939784 Spirit of St. Louis|spirit of saint louis v=0
a Q190211 Douglas DC-3|dc-3|dc3
a Q208075 McDonnell Douglas DC-10|dc-10 l=0
a Q62161 McDonnell Douglas MD-11|md-11
a Q852 Lockheed L-1011 TriStar|tristar
a Q26159 De Havilland Comet h=0
a Q26066 Junkers Ju 52|ju 52
a Q182012 Lockheed C-5 Galaxy|c-5 galaxy|c-5 l=75.3 w=67.89
a Q182027 Lockheed C-130 Hercules|c-130|c-130 hercules
a Q211369 Boeing C-17 Globemaster III|c-17
a Q174534 Boeing B-52 Stratofortress|b-52|b52
a Q180285 Northrop B-2 Spirit|b-2|b-2 spirit|stealth bomber l=21
a Q184870 Boeing B-29 Superfortress|b-29
a Q185000 Boeing B-17 Flying Fortress|b-17|flying fortress
a Q100026 F-16 Fighting Falcon|f-16|f16 l=15.06 w=9.96
a Q133324 F-22 Raptor|f-22|f22
a Q29261 F-35 Lightning II|f-35|f35 l=15.7 w=10.7
a Q29251 F-15 Eagle|f-15
a Q34945 F-14 Tomcat|f-14 l=19.1
a Q190114 SR-71 Blackbird|sr-71|blackbird
a Q29190 Supermarine Spitfire|spitfire
a Q155639 Messerschmitt Bf 109|bf 109
a Q140254 Messerschmitt Me 262|me 262
a Q192075 P-51 Mustang|p-51
a Q151384 Eurofighter Typhoon|eurofighter
a Q190973 Dassault Rafale|rafale
a Q223365 Bell X-1|x-1
a Q221269 North American X-15|x-15
a Q244479 Cessna 172
a Q429894 Comac C919|c919
a Q217964 LZ 129 Hindenburg|hindenburg airship|the hindenburg
'''
live = lambda c: [x for x in c if 'P582' not in x.get('q', {}) and x['v'] not in ('somevalue', 'novalue')]
best = lambda c: [x for x in c if x['r'] == 'p'] or c
def metres(x): return float(x['v']['n']) * UNIT[x['v']['u']] if isinstance(x['v'], dict) and x['v']['u'] in UNIT else None
def show(v): return f'{v:.3f}'.rstrip('0').rstrip('.') if v else ''
def day(v):
    t, p = v; y, r = t[:5], t[5:11]
    return (y if y[0] == '-' else y[1:]).lstrip('0') + (r if p == 11 else r[:3] if p == 10 else '') if p >= 9 else ''
names, rows, order = [], [], 'btkmswrducypa'
for l in LIST.strip().splitlines():
    k, q, rest = l.split(' ', 2)
    fix = {}; note = ''
    if ' n=' in rest: rest, note = rest.split(' n=', 1)
    while m := re.search(r' (h|l|s|tip|f|o|w|x|g|v|c)=(\S+)$', rest): fix[m[1]] = m[2]; rest = rest[:m.start()]
    c = O[q]['c'] if q != '-' else {}
    def size(p, key):
        if key in fix: return '' if fix[key] == '0' else fix[key]
        v = [x for x in live(c.get(p, [])) if metres(x)]
        arch = [x for x in v if 'Q24192182' in x.get('q', {}).get('P1013', [])]
        v = [x for x in v if 'Q31271474' not in x.get('q', {}).get('P1013', [])]
        return show(metres((arch or best(v))[0])) if arch or v else ''
    def date(ps, key):
        if key in fix: return '' if fix[key] == '0' else fix[key]
        for p in ps:
            v = [x['v'] for x in live(c.get(p, [])) if isinstance(x['v'], list)]
            if v: return min((day(x) for x in v), key=lambda d: (len(d) < 5, d))
        return ''
    def event(kinds, key):
        if key in fix: return '' if fix[key] == '0' else fix[key]
        v = [day(x['q']['P585'][0]) for x in c.get('P793', []) if x['v'] in kinds and isinstance(x.get('q', {}).get('P585', [None])[0], list)]
        return min(v) if v else ''
    tip = fix.get('tip') or next((show(metres(x)) for x in live(c.get('P2048', [])) if 'Q26970842' in x.get('q', {}).get('P1013', []) and metres(x)), '')
    floors = fix.get('f') or next((x['v']['n'].lstrip('+') for x in best(live(c.get('P1101', []))) if isinstance(x['v'], dict)), '')
    lands = ' '.join(dict.fromkeys(iso.get(x['v'], '') for x in live(c.get('P17', [])) if iso.get(x['v']) not in (None, 'DD', 'SU')))
    if k in 'pa': lands = ''
    lands = fix.get('c', lands)
    # What is written there as the height of a ship is its masts, its draught or its hull
    h = size('P2048', 'h') if k != 'p' else ''
    if tip in ('0', h): tip = ''
    if k == 'p': d = [event(('Q596643',), 'g') if 'g' in fix or event(('Q596643',), 'g') else '', event(('Q1501837',), 'v'), event(('Q906512',), 'x')]
    elif k == 'a': d = [date(['P606'], 'g'), date(['P729'], 'v'), '']
    else: d = [date(['P1619', 'P571'] if k != 'm' else ['P1619'], 'o'), '', '']
    r = [lands, h, tip, size('P2043', 'l'), size('P2787', 's') if k == 'r' else size('P2050', 'w') if k == 'a' else '', '' if floors == '0' or k not in 'bt' else floors, *d, note]
    if not any(r[1:]): print('nothing about', rest); continue
    n = rest.split('|'); names.append((order.index(k), k + rest)); rows.append((order.index(k), r))
open(f'{out}/things.names', 'w', encoding='utf8').write('\n'.join(n for _, n in sorted(names, key=lambda x: x[0])) + '\n')
open(f'{out}/things.txt', 'w', encoding='utf8').write('#Wikidata, CC0 1.0; read 2026-12-25; made by tools/things.py\n' + '\n'.join('\t'.join(r) for _, r in sorted(rows, key=lambda x: x[0])) + '\n')
print(len(rows), 'things')
# ---- languages
T = json.load(open(f'{dl}/ti.json'))['supplemental']['territoryInfo']; L = json.load(open(f'{dl}/lang.json'))['main']['en']['localeDisplayNames']['languages']
total, where = collections.Counter(), collections.defaultdict(list)
SAME = {'fil': 'fil', 'pnb': 'pa', 'lah': 'pa'}
for c, v in T.items():
    one = collections.Counter(); off = {}
    for l, x in v.get('languagePopulation', {}).items():
        b = l.split('_')[0]; n = float(x['_populationPercent']) / 100 * float(v['_population']); one[SAME.get(b, b)] = max(one[SAME.get(b, b)], n)  # two ways of writing it are the same people
        if x.get('_officialStatus', '') in ('official', 'de_facto_official'): off[SAME.get(b, b)] = 1
    for l, n in one.items(): total[l] += n; where[l].append((n, c, off.get(l, 0)))
# Punjabi and Hausa: the share there is far from the counts of Pakistan and Nigeria
skip = {'pa', 'ha', 'zxx', 'und', 'gsw', 'apd', 'apc', 'skr', 'mul'}
name = {'zh': 'Chinese|mandarin|mandarin chinese', 'fa': 'Persian|farsi', 'bn': 'Bengali|bangla', 'fil': 'Filipino|tagalog', 'pa': 'Punjabi|panjabi', 'nl': 'Dutch|flemish', 'he': 'Hebrew', 'el': 'Greek', 'ku': 'Kurdish', 'my': 'Burmese', 'ro': 'Romanian|moldovan', 'ms': 'Malay', 'sr': 'Serbian', 'nb': 'Norwegian|norwegian bokmål', 'yue': 'Cantonese', 'kl': 'Greenlandic|kalaallisut', 'ps': 'Pashto', 'ka': 'Georgian', 'gd': 'Scottish Gaelic|scots gaelic', 'ga': 'Irish|irish gaelic|gaelic', 'or': 'Odia|oriya', 'ug': 'Uyghur|uighur'}
# The shares of single countries are often far off there (Spanish in the Philippines, English in Sudan), so none is written down.
# A total stands only where it is near the other counts that are known; the rest of the languages have their countries and no number.
SURE = set('''English,Chinese,Hindi,Spanish,Arabic,French,Bengali,Portuguese,Russian,Indonesian,Urdu,German,Japanese,Telugu,Marathi,Vietnamese,Tamil,Persian,Wu Chinese,Turkish,Cantonese,Korean,Filipino,Italian,Gujarati,Thai,Kannada,Malayalam,Odia,Polish,Burmese,Uzbek,Igbo,Malagasy,Sinhala,Khmer,Kazakh,Swedish,Czech,Hungarian,Greek,Hebrew,Catalan,Serbian,Bulgarian,Danish,Slovak,Croatian,Finnish,Norwegian,Georgian,Slovenian,Lithuanian,Maltese,Luxembourgish,Icelandic,Welsh,Basque,Navajo,Hawaiian,Faroese,Greenlandic,Scottish Gaelic'''.split(','))
MAINLY = set('''Javanese,Kurdish,Sundanese,Nigerian Pidgin,Cebuano,Zulu,Xhosa,Afrikaans,Uyghur,Tibetan,Kashmiri,Sindhi,Bhojpuri,Maithili,Assamese,Oromo,Akan,Ewe,Ganda,Kikuyu,Tatar,Galician,Breton,Corsican,Sardinian,Occitan,Cherokee,Romansh,Western Frisian,Santali,Konkani,Venetian,Lombard,Kabyle,Marwari,Magahi'''.split(','))
rowsL = []
def two(n): d = 10 ** max(len(str(int(n))) - 2, 0); return int(round(n / d) * d)
for l, n in total.most_common():
    if l in skip or l not in L and l not in name or n < 20000: continue
    if n < 900000 and l not in ('ga', 'cy', 'eu', 'is', 'mt', 'lb', 'br', 'gd', 'kl', 'fo', 'rm', 'mi', 'haw', 'nv', 'chr', 'sm', 'to', 'fj', 'dv', 'co', 'fy'): continue
    w = sorted(where[l], reverse=True)
    main = name.get(l, L.get(l, '')); en = main.split('|')[0]; off = ' '.join(c for _, c, o in w if o)
    if l in ('nb', 'nn') or not (off or en in SURE or en in MAINLY): continue
    rowsL.append(f"{main}\t{two(n) if en in SURE else ''}\t{' '.join(c for k, (_, c, o) in enumerate(w) if o or k == 0)}\t{'official' if off else ''}")
open(f'{out}/tongues.txt', 'w', encoding='utf8').write('#Unicode CLDR 49, territory information, Unicode License v3, copyright Unicode, Inc.; read 2026-12-25; made by tools/things.py\n' + '\n'.join(rowsL) + '\n')
print(len(rowsL), 'languages')

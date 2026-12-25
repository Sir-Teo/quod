"""Makes ../src/particles.txt from the table of masses and widths of the Particle Data Group:
python3 -I particles.py mass_width_2026.txt > ../src/particles.txt

Masses and widths are taken from there; names, spins and quarks stand in this file, from the summary tables of the same
review. A lifetime is the reduced Planck constant divided by the width."""
import sys

# id, name, other names, symbol, family, quarks, charge in thirds, spin in halves, antiparticle
ROWS = """
2|up quark|up|u|quark||2|1|up antiquark
1|down quark|down|d|quark||-1|1|down antiquark
4|charm quark|charm|c|quark||2|1|charm antiquark
3|strange quark|strange|s|quark||-1|1|strange antiquark
6|top quark|top;truth quark|t|quark||2|1|top antiquark
5|bottom quark|bottom;beauty quark|b|quark||-1|1|bottom antiquark
11|electron|beta particle|e⁻|lepton||-3|1|positron
13|muon|mu|μ⁻|lepton||-3|1|antimuon
15|tau|tau lepton;tauon|τ⁻|lepton||-3|1|antitau
12|electron neutrino||νe|lepton||0|1|electron antineutrino
14|muon neutrino|mu neutrino|νμ|lepton||0|1|muon antineutrino
16|tau neutrino||ντ|lepton||0|1|tau antineutrino
22|photon|light particle;gamma particle|γ|boson||0|2|itself
21|gluon||g|boson||0|2|itself
24|W boson|w;w particle;w+ boson|W⁺|boson||3|2|W⁻ boson
23|Z boson|z;z particle;z0 boson|Z⁰|boson||0|2|itself
25|Higgs boson|higgs;higgs particle;god particle|H⁰|boson||0|0|itself
2212|proton||p|baryon|uud|3|1|antiproton
2112|neutron||n|baryon|udd|0|1|antineutron
3122|lambda baryon|lambda;lambda particle|Λ⁰|baryon|uds|0|1|antilambda
3222|sigma plus|positive sigma;sigma+|Σ⁺|baryon|uus|3|1|antisigma minus
3212|sigma zero|neutral sigma;sigma0|Σ⁰|baryon|uds|0|1|antisigma zero
3112|sigma minus|negative sigma;sigma-|Σ⁻|baryon|dds|-3|1|antisigma plus
3322|xi zero|neutral xi;xi0;cascade zero|Ξ⁰|baryon|uss|0|1|antixi zero
3312|xi minus|negative xi;xi-;cascade minus|Ξ⁻|baryon|dss|-3|1|antixi plus
3334|omega minus|omega baryon;omega-|Ω⁻|baryon|sss|-3|3|antiomega plus
4122|charmed lambda|lambda c;lambda_c|Λc⁺|baryon|udc|3|1|charmed antilambda
211|charged pion|pion;pi meson;pi plus;pi+;positive pion|π⁺|meson|u anti-d|3|0|negative pion
111|neutral pion|pi zero;pi0|π⁰|meson|u anti-u and d anti-d, mixed|0|0|itself
321|charged kaon|kaon;k plus;k+;positive kaon;k meson|K⁺|meson|u anti-s|3|0|negative kaon
310|short-lived kaon|k short;k-short;ks|KS⁰|meson|d anti-s and s anti-d, mixed|0|0|itself, nearly
130|long-lived kaon|k long;k-long;kl|KL⁰|meson|d anti-s and s anti-d, mixed|0|0|itself, nearly
221|eta meson|eta|η|meson|u anti-u, d anti-d and s anti-s, mixed|0|0|itself
113|neutral rho meson|rho meson;rho|ρ⁰|meson|u anti-u and d anti-d, mixed|0|2|itself
223|omega meson||ω|meson|u anti-u and d anti-d, mixed|0|2|itself
333|phi meson|phi|φ|meson|s anti-s|0|2|itself
411|charged D meson|d meson;d plus;d+|D⁺|meson|c anti-d|3|0|negative D meson
421|neutral D meson|d zero;d0|D⁰|meson|c anti-u|0|0|neutral anti-D meson
431|strange D meson|ds meson|Ds⁺|meson|c anti-s|3|0|negative strange D meson
443|J/psi|j/psi meson;j psi;jpsi|J/ψ|meson|c anti-c|0|2|itself
521|charged B meson|b meson;b plus;b+|B⁺|meson|u anti-b|3|0|negative B meson
511|neutral B meson|b zero;b0|B⁰|meson|d anti-b|0|0|neutral anti-B meson
531|strange B meson|bs meson|Bs⁰|meson|s anti-b|0|0|strange anti-B meson
553|upsilon|upsilon meson|Υ|meson|b anti-b|0|2|itself
"""
seen = {}
for l in open(sys.argv[1]):
    if l[0] != '*' and l.strip():
        l = l.rstrip('\n').ljust(128)
        for k in range(0, 32, 8):
            if l[k:k + 8].strip():
                seen[int(l[k:k + 8])] = [l[33:51], l[52:60], l[61:69], l[70:88], l[89:97], l[98:106]]
num = lambda t: t.strip().lstrip('+-').replace('E+00', '').replace('E', 'e')
print("""#edition\tReview of Particle Physics 2026
#source\tParticle Data Group, Review of Particle Physics 2026, table of masses, widths and particle numbers\tCC BY 4.0\t2026-12-25
#name\tother names\tsymbol\tfamily\tquarks\tcharge in thirds\tspin in halves\tantiparticle\tmass, GeV\tup\tdown\twidth, GeV\tup\tdown""")
for row in ROWS.strip().split('\n'):
    n, rest = row.split('|', 1)
    print('\t'.join(rest.split('|') + [num(x) for x in seen.get(int(n), [''] * 6)]))

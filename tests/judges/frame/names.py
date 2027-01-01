"""The names of functions and constants in every language the frame reads or writes.

The first column is Quod's own name, which the frame uses inside. "-" means: not there, so
writing it raises an error. A text with {0} is a template for writing and is not read back.
Maxima's share packages (orthogonal polynomials, lcm) are a separate package of Ubuntu and not used.
"""

DIALECTS = ('quod', 'gp', 'maxima', 'sympy', 'octave', 'r', 'python', 'gap')

# quod        gp             maxima            sympy          octave        r             python (numpy, scipy)
FUNCTIONS = '''
Sin           sin            sin               sin            sin           sin           np.sin
Cos           cos            cos               cos            cos           cos           np.cos
Tan           tan            tan               tan            tan           tan           np.tan
Sec           1/cos({0})     sec               sec            sec           1/cos({0})    1/np.cos({0})
Csc           1/sin({0})     csc               csc            csc           1/sin({0})    1/np.sin({0})
Cot           cotan          cot               cot            cot           1/tan({0})    1/np.tan({0})
ArcSin        asin           asin              asin           asin          asin          np.arcsin
ArcCos        acos           acos              acos           acos          acos          np.arccos
ArcTan        atan           atan              atan           atan          atan          np.arctan
Sinh          sinh           sinh              sinh           sinh          sinh          np.sinh
Cosh          cosh           cosh              cosh           cosh          cosh          np.cosh
Tanh          tanh           tanh              tanh           tanh          tanh          np.tanh
Sech          1/cosh({0})    sech              sech           sech          1/cosh({0})   1/np.cosh({0})
Csch          1/sinh({0})    csch              csch           csch          1/sinh({0})   1/np.sinh({0})
Coth          1/tanh({0})    coth              coth           coth          1/tanh({0})   1/np.tanh({0})
ArcSinh       asinh          asinh             asinh          asinh         asinh         np.arcsinh
ArcCosh       acosh          acosh             acosh          acosh         acosh         np.arccosh
ArcTanh       atanh          atanh             atanh          atanh         atanh         np.arctanh
Exp           exp            exp               exp            exp           exp           np.exp
Log           log            log               log            log           log           np.log
Sqrt          sqrt           sqrt              sqrt           sqrt          sqrt          np.sqrt
Abs           abs            abs               Abs            abs           abs           np.abs
Sign          sign           signum            sign           sign          sign          np.sign
Floor         floor          floor             floor          floor         floor         np.floor
Ceiling       ceil           ceiling           ceiling        ceil          ceiling       np.ceil
Max           -              max               Max            -             max           -
Min           -              min               Min            -             min           -
Re            real           realpart          re             real          Re            np.real
Im            imag           imagpart          im             imag          Im            np.imag
Arg           arg            carg              arg            arg           Arg           np.angle
Conjugate     conj           conjugate         conjugate      conj          Conj          np.conj
Factorial     ({0})!         factorial         factorial      factorial     factorial     scipy.special.factorial
Binomial      binomial       binomial          binomial       nchoosek      choose        scipy.special.binom
Gamma         gamma          gamma             gamma          gamma         gamma         scipy.special.gamma
Erf           (1-erfc({0}))  erf               erf            erf           -             scipy.special.erf
Erfc          erfc           erfc              erfc           erfc          -             scipy.special.erfc
Erfi          -              erfi              erfi           erfi          -             scipy.special.erfi
Beta          -              beta              (gamma({0})*gamma({1})/gamma({0}+{1}))  beta          beta          scipy.special.beta
Zeta          zeta           zeta              zeta           -             -             scipy.special.zeta
PolyLog       polylog        -                 polylog        -             -             -
PolyGamma     -              -                 polygamma      -             -             scipy.special.polygamma
ProductLog    lambertw       lambert_w         LambertW       -             -             -
BesselJ       besseljh       bessel_j          besselj        besselj       -             scipy.special.jv
BesselY       bessely        bessel_y          bessely        bessely       -             scipy.special.yv
BesselI       besseli        bessel_i          besseli        besseli       -             scipy.special.iv
BesselK       besselk        bessel_k          besselk        besselk       -             scipy.special.kv
AiryAi        airy({0})[1]   airy_ai           airyai         -             -             -
AiryBi        airy({0})[2]   airy_bi           airybi         -             -             -
ExpIntegralEi -              expintegral_ei    Ei             -             -             scipy.special.expi
SinIntegral   -              expintegral_si    Si             -             -             -
CosIntegral   -              expintegral_ci    Ci             -             -             -
LogIntegral   -              expintegral_li    li             -             -             -
FresnelS      -              fresnel_s         fresnels       -             -             -
FresnelC      -              fresnel_c         fresnelc       -             -             -
EllipticK     -              elliptic_kc       elliptic_k     -             -             scipy.special.ellipk
EllipticE     -              elliptic_ec       elliptic_e     -             -             scipy.special.ellipe
HarmonicNumber -             -                 harmonic       -             -             -
HeavisideTheta -             -                 Heaviside      -             -             -
LegendreP     pollegendre    -                 legendre       -             -             scipy.special.eval_legendre
HermiteH      polhermite     -                 hermite        -             -             scipy.special.eval_hermite
LaguerreL     -              -                 laguerre       -             -             scipy.special.eval_laguerre
ChebyshevT    -              -                 chebyshevt     -             -             scipy.special.eval_chebyt
ChebyshevU    -              -                 chebyshevu     -             -             scipy.special.eval_chebyu
Mod           ({0})%({1})    mod               Mod            mod           ({0})%%({1})  np.mod
GCD           gcd            gcd               gcd            gcd           -             np.gcd
LCM           lcm            -                 lcm            lcm           -             np.lcm
'''

CONSTANTS = '''
Pi            Pi             %pi               pi             pi            pi            np.pi
E             exp(1)         %e                E              e             exp(1)        np.e
I             I              %i                I              1i            1i            1j
Infinity      oo             inf               oo             Inf           Inf           np.inf
EulerGamma    Euler          %gamma            EulerGamma     -             -             np.euler_gamma
Catalan       Catalan        %catalan          Catalan        -             -             -
GoldenRatio   -              %phi              GoldenRatio    -             -             -
'''

# Read, but never written.
ALSO = {
    'gp': {'besselj': 'BesselJ'},
    'maxima': {'infinity': 'ComplexInfinity', 'und': 'Indeterminate', 'ind': 'Indeterminate', 'gamma_incomplete': 'Gamma', 'li': 'PolyLog'},
    'sympy': {'zoo': 'ComplexInfinity', 'nan': 'Indeterminate', 'uppergamma': 'Gamma', 'beta': 'Beta', 'ln': 'Log', 'binomial': 'Binomial', 'exp_polar': 'Exp'},
    'octave': {'NaN': 'Indeterminate', 'NA': 'Indeterminate', 'I': 'I', 'Pi': 'Pi'},
    'r': {'NaN': 'Indeterminate', 'NA': 'Indeterminate', 'I': 'I', 'Pi': 'Pi'},
    'python': {'NaN': 'Indeterminate', 'I': 'I', 'Pi': 'Pi', 'Infinity': 'Infinity'},
    'gap': {'infinity': 'Infinity'},
    'quod': {},
}

WRITE, READ = {d: {} for d in DIALECTS}, {d: dict(ALSO[d]) for d in DIALECTS}
for table in (FUNCTIONS, CONSTANTS):
    for line in table.strip().splitlines():
        first, *rest = line.split()
        for d, name in zip(DIALECTS[1:], rest):
            if name != '-':
                WRITE[d][first] = name
                if '{' not in name and '(' not in name:
                    READ[d].setdefault(name, first)
WRITE['gp']['BesselJ'] = 'besselj'

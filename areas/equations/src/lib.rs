//! Differential equations: solved by the type they have, followed in small steps where no formula is known, and drawn.
//!
//! Typical questions: y'' + y = 0 | solve y' = 2y, y(0) = 3 | what type of differential equation is y' + y = y^2 | slope field of
//! y' = x - y | y(2) if y' = x^2 + y^2 ... | phase portrait of x' = y, y' = -x | is y = E^x a solution of y'' = y
//! Truth: every solution is put back into its equation; linear equations are proved by the checker of the kernel; numbers have
//! bounds from intervals or two runs; 200 equations were compared with SymPy
//! Traps: constant solutions lost by dividing; singular solutions; solutions that end; "all" is said only where it was shown;
//! letters without values; y(0) = 1 is a value and y(x + 1) a product
//! Later: partial differential equations, delays, boundary problems with a parameter, symmetries, the algorithm of Kovacic
#![forbid(unsafe_code)]
use quod_area::Basis::{Certified, Exact, Machine};
use quod_area::{Area, Claim, Entry};
mod first;
mod flow;
mod form;
mod numbers;
mod plane;
mod read;
mod second;
mod solve;
mod tool;

const REFEREE: &str = "SymPy 1.14, dsolve and checkodesol; the types as in W. E. Boyce and R. C. DiPrima, Elementary Differential Equations";
const NUMBERS: &str = "E. Hairer, S. P. Norsett, G. Wanner, Solving Ordinary Differential Equations I; mpmath, odefun with 30 digits";


pub const AREA: Area = Area::new("equations", "Differential equations", &[
    // ---------- kinds ----------
    Entry::kind("ODE", "a differential equation, with start values if there are any: y' = 2y, y(0) = 3", read::is_single).read(read::single).said(read::said)
        .samples(&[("y'' + y = 0", "{{Derivative[2][y][x] + y[x] == 0}, y, x}"), ("dy/dx = x y, y(0) = 1", "{{Derivative[1][y][x] == x*y[x], y[0] == 1}, y, x}"), ("(2x + y) dx + (x - 3) dy = 0", "{{2*x + y[x] + (x - 3)*Derivative[1][y][x] == 0}, y, x}")]),
    Entry::kind("ODESystem", "two or three differential equations together: x' = y, y' = -x", read::is_system).read(read::system).said(read::said)
        .samples(&[("x' = y, y' = -x", "{{Derivative[1][x][t] == y[t], Derivative[1][y][t] == -x[t]}, {x, y}, t}")]),
    Entry::kind("PlaneSystem", "two equations of the first order or one of the second", |e| read::is_system(e) || read::is_single(e)).read(|t| read::system(t).or_else(|| read::single(t))).said(read::said)
        .samples(&[("x' = y, y' = -x", "{{Derivative[1][x][t] == y[t], Derivative[1][y][t] == -x[t]}, {x, y}, t}"), ("x'' + x = 0", "{{Derivative[2][x][t] + x[t] == 0}, x, t}")]),
    Entry::kind("SolvedODE", "the solutions of an equation that is typed alone", |e| e.is_list()).read(read::typed).only("=&'|=&’|=&′|=&`|=&\"|=&”|=&/d|=&/ d|=&y^(|=&ẏ|=&ẋ|=&ÿ|=&ẍ|=&dx|=&dt").samples(&[("y'' + y = 0", "SolveODE[{{Derivative[2][y][x] + y[x] == 0}, y, x}]")]).cards(&[("Some of them", "SolutionCurves[#]")]),
    Entry::kind("ODETry", "a function that may be a solution: y = E^x", read::is_try).read(read::attempt).samples(&[("y = e^x", "y == E^x"), ("sin(x)", "Sin[x]")]),
    Entry::kind("ODETypeName", "separable, linear, nonlinear, exact, homogeneous, autonomous or Bernoulli", |e| e.as_str().is_some()).read(read::type_name).samples(&[("separable", "\"separable\""), ("a linear equation", "\"linear\"")]),
    Entry::kind("ODERange", "from where to where, or Automatic", |e| e.is_sym("Automatic") || e.is_list() && e.len() == 2).read(read::range).samples(&[("0 to 5", "{0, 5}"), ("-2 to 2", "{-2, 2}")]),
    Entry::kind("ODEPlace", "a number, also written x = 2", read::is_place).read(read::place).samples(&[("2", "2"), ("0.5", "1/2"), ("x = 1", "1")]),
    // ---------- solutions ----------
    Entry::search("SolveODE[equation: ODE] -> List", "the solutions of a differential equation, with the lost and the singular ones", solve::solve, Claim::Nothing).cite(REFEREE)
        .ask(&["(solve|solve for y|integrate) [the] (differential equation|ode|equation|initial value problem|ivp|linear equation|separable equation|) {equation}",
            "(solution|solutions|general solution|particular solution|find the general solution|find the solution|find the particular solution|all solutions|exact solution|what is the solution|what is the general solution) (of|to|for) [the] (differential equation|ode|equation|initial value problem|ivp|) {equation}",
            "(differential equation|ode|ivp|initial value problem|dsolve|bernoulli equation|bernoulli|riccati equation|clairaut equation|separable equation|separable differential equation|exact equation|exact differential equation|homogeneous equation|homogeneous differential equation|linear differential equation|logistic equation|euler equation|cauchy-euler equation|euler-cauchy equation|airy equation|airy's equation|bessel equation|bessel's equation|legendre equation|legendre's equation|hermite equation|laguerre equation|chebyshev equation|lagrange equation|damped oscillator|harmonic oscillator|exponential growth|exponential decay|decay equation|half life equation|radioactive decay|newton cooling|newton's law of cooling|growth equation|population growth|population) {equation}",
            "y (if|when|given|given that|where) {equation}", "(which function satisfies|what function satisfies|which functions satisfy) {equation}"])
        .examples(&[("solve y' = 2y, y(0) = 3", "{{y[x] -> 3*E^(2*x)}}"), ("general solution of y'' - 3y' + 2y = 0", "{{y[x] -> C[1]*E^(2*x) + C[2]*E^x}}"), ("solve dy/dx = 2x", "{{y[x] -> x^2 + C[1]}}"),
            ("differential equation y' = x + y, y(0) = 1", "{{y[x] -> 2*E^x - x - 1}}"), ("bernoulli equation y' + y = y^2", "{{y[x] -> -1/(C[1]*E^x - 1)}, {y[x] -> 0}}"), ("solve y' + y = x y^3", "{{y[x] -> 1/Sqrt[x + C[1]*E^(2*x) + 1/2]}, {y[x] -> -1/Sqrt[x + C[1]*E^(2*x) + 1/2]}, {y[x] -> 0}}"), ("solve y'' + 4y = 0, y(0) = 0, y(pi) = 1", "refused No solution of this equation"),
            // lost solutions, starts on a line without a slope, complex branches
            ("SolveODE[{{Derivative[1][y][x] == 1/x, y[-1] == 0}, y, x}]", "{{y[x] -> Log[-x]}}"),
            ("SolveODE[{{x*Derivative[1][y][x] == -y[x], y[0] == 0}, y, x}]", "{{y[x] -> 0}}"),
            ("SolveODE[{{x*Derivative[1][y][x] + y[x] == x^2, y[0] == 0}, y, x}]", "{{y[x] -> x^2/3}}"),
            ("SolveODE[{{Derivative[2][y][x] == 0, y[0] == 1, y[0] == 2}, y, x}]", "refused No solution of this equation"),
            ("SolveODE[{{x^2*Derivative[2][y][x] + x*Derivative[1][y][x] - y[x] == 0, y[0] == 0, Derivative[1][y][0] == 1}, y, x}]", "{{y[x] -> x}}"),
            ("SolveODE[{{Derivative[1][y][x]^2 + y[x]^2 == -1}, y, x}]", "refused no real function was found"),
            ("SolveODE[{{Derivative[1][y][x]^2 + y[x]^2 == 0}, y, x}]", "{{y[x] -> 0}}"),
            ("SolveODE[{{Derivative[1][y][x] == x/y[x], y[0] == 0}, y, x}]", "{{y[x] -> x}, {y[x] -> -x}}"),
            ("SolveODE[{{Derivative[1][y][x] == -x/y[x], y[0] == 0}, y, x}]", "refused gives no slope"),
            ("SolveODE[{{Derivative[1][y][x]^2 == 4*y[x], y[0] == 0}, y, x}]", "{{y[x] -> x^2}, {y[x] -> 0}}"),
            ("SolveODE[{{Derivative[1][y][x] == y[x]/(x + y[x]^3)}, y, x}]", "{(x - y[x]^3/2)/y[x] == C[1], y[x] == 0}"),
            ("SolveODE[{{Derivative[2][y][x] == 2*y[x]*Derivative[1][y][x], y[0] == 0, Derivative[1][y][0] == 1}, y, x}]", "{{y[x] -> Tan[x]}}"),
            ("SolveODE[{{Derivative[1][y][x]^3 == y[x]^2}, y, x}]", "{3*Abs[y[x]]^(4/3)/y[x] - x == C[1], y[x] == 0}"),
            ("SolveODE[{{Derivative[1][y][x] == 3*y[x]^(2/3), y[0] == -1}, y, x}]", "refused root of a negative number"),
            ("SolveODE[{{Derivative[1][y][x] == Sqrt[y[x]], y[0] == 1}, y, x}]", "{{y[x] -> (x + 2)^2/4}}"), ("SolveODE[{{Derivative[1][y][x] == Sqrt[1 - y[x]^2], y[0] == 0}, y, x}]", "{{y[x] -> Sin[x]}}")]).revision(2),
    Entry::run("ODEByType[equation: ODE] -> List", "the solutions by the method for the type of the equation, with its steps", Exact, solve::by_type).cite(REFEREE)
        .examples(&[("ODEByType[{{Derivative[1][y][x] + y[x] == x*y[x]^3}, y, x}]", "{{y[x] -> 1/Sqrt[x + C[1]*E^(2*x) + 1/2]}, {y[x] -> -1/Sqrt[x + C[1]*E^(2*x) + 1/2]}, {y[x] -> 0}}"),
            ("ODEByType[{{y[x] == x*Derivative[1][y][x] + Derivative[1][y][x]^2}, y, x}]", "{{y[x] -> C[1]^2 + C[1]*x}, {y[x] -> -x^2/4}}"),
            ("ODEByType[{{2*x*y[x] + (x^2 - 1)*Derivative[1][y][x] == 0}, y, x}]", "{{y[x] -> C[1]/(x^2 - 1)}}"),
            ("ODEByType[{{x^2*Derivative[2][y][x] + x*Derivative[1][y][x] - y[x] == 0}, y, x}]", "{{y[x] -> C[2]*x + C[1]/x}}"),
            ("ODEByType[{{Derivative[1][y][x] == x^2 + y[x]^2}, y, x}]", "refused No method here"),
            ("ODEByType[{{Derivative[1][y][x] == 1/x, y[0] == 1}, y, x}]", "refused fixes no solution"), ("ODEByType[{{x^2*Derivative[2][y][x] + 3*x*Derivative[1][y][x] + y[x] == 0}, y, x}]", "{{y[x] -> C[1]/x + C[2]*Log[x]/x}}")]).revision(2),
    Entry::run("SolveODESystem[equations: ODESystem] -> List", "the solutions of a linear system with constant coefficients", Exact, plane::solve).cite(REFEREE)
        .ask(&["(solve|solution of|general solution of|solutions of) [the] [linear] (system|system of equations|system of differential equations|differential equations|equations|system of odes|) {equations}", "(system|system of differential equations|differential equations) {equations}"])
        .examples(&[("solve the system x' = y, y' = -x, x(0) = 1, y(0) = 0", "{{x[t] -> Cos[t], y[t] -> -Sin[t]}}")]),
    Entry::run("CheckODESolution[function: ODETry, equation: ODE] -> Truth", "is this a solution? It is put in", Exact, solve::check).cite(REFEREE)
        .ask(&["is {function} a solution (of|to|for) [the] (differential equation|ode|equation|) {equation}", "(does|verify that|check that|check whether|check if|show that|is it true that) {function} (solve|solves|satisfy|satisfies|is a solution of|is a solution to|fits) [the] (differential equation|ode|equation|) {equation}"])
        .examples(&[("is y = e^(2x) a solution of y'' - 4y = 0", "True"), ("does y = x^2 satisfy y' = 2y", "False"), ("verify that y = sin(x) is a solution of y'' + y = 0", "True"), ("is y = x^2/4 a solution of y' = sqrt(y)", "refused In one part only")]).revision(2),
    // ---------- what it is ----------
    Entry::run("ODEType[equation: ODE] -> List", "order, linear or not, and the types of the textbook that it has", Exact, solve::kinds).cite(REFEREE)
        .ask(&["(what type of|what kind of|which type of) (differential equation|ode|equation|) is {equation}", "(classify|type of|order of|order and type of|classification of|what is the order of|what order is|determine the order of|identify) [the] (differential equation|ode|equation|) {equation}", "is [the] (differential equation|ode|equation|) {equation} linear or (nonlinear|non linear|not)"])
        .examples(&[("what type of differential equation is y' + y = y^2", "{\"order\" -> 1, \"linear\" -> \"no\", \"types\" -> {\"autonomous\", \"separable\", \"Bernoulli\", \"Riccati\", \"exact with an integrating factor\"}}"), ("order of y''' + x y' = 0", "{\"order\" -> 3, \"linear\" -> \"yes\", \"right side\" -> \"0 (homogeneous)\"}")]),
    Entry::run("IsODEType[equation: ODE, type: ODETypeName] -> Truth", "is the equation separable, linear, exact and so on?", Exact, solve::is_kind).cite(REFEREE)
        .ask(&["is [the] (differential equation|ode|equation|) {equation} {type}", "(whether|determine whether|determine if|check if|check whether) [the] (differential equation|ode|equation|) {equation} is {type}"])
        .examples(&[("is y' = x y separable", "True"), ("is y' = y^2 linear", "False"), ("is y'' + y = x homogeneous", "False")]),
    Entry::run("CharacteristicEquation[equation: ODE] -> List", "the equation for r when E^(r x) is put in, and its roots", Exact, solve::characteristic).cite(REFEREE)
        .ask(&["(characteristic equation|characteristic polynomial|auxiliary equation|characteristic roots) (of|for) [the] (differential equation|ode|) {equation}"])
        .examples(&[("characteristic equation of y'' - 5y' + 6y = 0", "{\"characteristic equation\" -> r^2 - 5*r + 6 == 0, \"roots\" -> {2, 3}}"), ("CharacteristicEquation[{{x*y[x] + Derivative[2][y][x] == 0}, y, x}]", "refused have to be numbers")]),
    Entry::run("IntegratingFactor[equation: ODE] -> Any", "what an equation of the first order is multiplied with", Exact, solve::factor).cite(REFEREE)
        .ask(&["(integrating factor|find the integrating factor|find an integrating factor|what is the integrating factor) (of|for|to solve) [the] (differential equation|ode|equation|) {equation}"])
        .examples(&[("integrating factor for y' + 2y/x = x", "x^2"), ("integrating factor of y' - 3y = 0", "E^(-3*x)")]),
    Entry::run("ODEInterval[equation: ODE] -> Any", "the interval in which the solution through the start value lives", Exact, solve::interval).cite(REFEREE)
        .ask(&["(interval of existence|maximal interval|maximal interval of existence|interval of validity|interval of definition|domain of the solution|life time of the solution) (of|for|to) {equation}", "(where does|where) [the] [solution of] {equation} (blow up|end|stop existing|exist|break down|become infinite|go to infinity)", "when does [the] [solution of] {equation} (blow up|end|stop existing|break down|become infinite|go to infinity)"])
        .examples(&[("where does y' = y^2, y(0) = 1 blow up", "Interval[{-Infinity, 1}]"), ("interval of existence of y' = 1 + y^2, y(0) = 0", "Interval[{-Pi/2, Pi/2}]")]),
    Entry::run("EquilibriumSolutions[equation: ODE] -> List", "the constant solutions of y' = f(y), and which of them are stable", Exact, solve::equilibria).cite(REFEREE)
        .ask(&["(equilibrium solutions|equilibrium solution|constant solutions) (of|for) [the] (differential equation|ode|equation|) {equation}"])
        .examples(&[("equilibrium solutions of y' = y(1 - y)", "{\"y = 0\" -> \"unstable\", \"y = 1\" -> \"stable\"}")]),
    Entry::run("DFixedPoints[equations: PlaneSystem] -> List", "the points of rest of one or two equations, and of which sort they are", Exact, plane::equilibria).cite(REFEREE)
        .ask(&["(equilibrium points|equilibrium point|equilibria|critical points|critical point|fixed points|fixed point|points of rest|stationary points|steady states|steady state|stability|stability of the equilibria|phase line|classify the critical points|classify the equilibria|classify the equilibrium points|classify the equilibrium) (of|for) [the] (system|equation|differential equation|) {equations}"])
        .examples(&[("steady states of y' = y^2 - 4", "{\"y = -2\" -> \"stable\", \"y = 2\" -> \"unstable\"}"), ("equilibrium points of x' = y, y' = -x", "{\"(0, 0)\" -> \"centre\"}"), ("fixed points of x' = x(1 - y), y' = y(x - 1)", "{\"(0, 0)\" -> \"saddle, unstable\", \"(1, 1)\" -> \"centre of the linear part\"}")]),
    Entry::run("PowerSeriesSolution[equation: ODE, terms: Integer = 6] -> Any", "the first terms of the solution as a power series", Exact, solve::series).cite(REFEREE)
        .ask(&["(power series solution|series solution|taylor series of the solution|power series|taylor series) (of|for|to) [the] (differential equation|ode|equation|) {equation} & [(up to|to|with|with order|to order|up to order)] [{terms}] [(terms|order)]", "(solve) {equation} (by|with|using) [a] (power series|series|taylor series)"])
        .examples(&[("power series solution of y' = y, y(0) = 1", "y[x] -> x^6/720 + x^5/120 + x^4/24 + x^3/6 + x^2/2 + x + 1"), ("series solution of y'' = x y, y(0) = 1, y'(0) = 0", "y[x] -> x^6/180 + x^3/6 + 1"), ("PowerSeriesSolution[{{Derivative[1][y][x] == 1/x, y[0] == 1}, y, x}]", "refused has no value")]),
    // ---------- numbers ----------
    Entry::run("ODEValue[equation: ODE, place: ODEPlace] -> Number", "the value of a solution at a place, by a formula or in small steps with a bound for the error", Certified, numbers::value).cite(NUMBERS)
        .ask(&["value at {place} of the solution of {equation}", "{place} (if|for|given|given that|when|where|from) {equation}", "(estimate|value of|evaluate|approximate|approximation of) {place} (if|for|given|given that|when|where|from) {equation}", "(solve|numerically solve|solve numerically|) {equation} & [and] (find|at|evaluate at|for|what is|to find|find y at|value at|what is y at|find the value at|what is y when|then) {place}"])
        .examples(&[("find y(2) if y' = 2y, y(0) = 3", "3*E^4"), ("y' = x^2 + y^2, y(0) = 0, value at 1", "0.3502318"), ("ODEValue[{{Derivative[1][y][x] == y[x]^2, y[0] == 1}, y, x}, 5]", "refused does not reach")]),
    Entry::run("ODESteps[equation: ODE, step: ODEPlace, end: ODEPlace, method: Text = \"Runge-Kutta\"] -> Number", "the steps of Euler, Heun or Runge and Kutta one after the other", Machine, numbers::steps).cite(NUMBERS)
        .ask(&["(runge-kutta|runge kutta|rk4|runge-kutta method|runge kutta method|rk4 method|fourth order runge-kutta) [method] (for|with|on|) {equation} & (with|using|,|) (h =|step|step size|with step|with step size|step size of|h) {step} & [,] (find y at|find|y at|to|up to|until|estimate y at|approximate y at|at) {end}"])
        .examples(&[("ODESteps[{{Derivative[1][y][x] == x + y[x], y[0] == 1}, y, x}, 1/10, 1/5]", "1.242805142"), ("ODESteps[{{Derivative[1][y][x] == y[x], y[0] == 1}, y, x}, 1/10, 1/2, \"Euler\"]", "1.61051"), ("ODESteps[{{Derivative[1][y][x] == y[x], y[0] == 1}, y, x}, 1/10, 1/2]", "1.648720639")]),
    Entry::means("EulerMethod[equation: ODE, step: ODEPlace, end: ODEPlace] -> Number", "the steps of Euler one after the other", "ODESteps[equation, step, end, \"Euler\"]")
        .ask(&["(euler's method|euler method|eulers method|method of euler|forward euler) (for|with|on|) {equation} & (with|using|,|) (h =|step|step size|with step|with step size|step size of|h) {step} & [,] (find y at|find|y at|to|up to|until|estimate y at|approximate y at|at) {end}"])
        .examples(&[("euler's method for y' = y, y(0) = 1, h = 0.1, find y(0.5)", "1.61051")]),
    // ---------- pictures ----------
    Entry::run("SlopeFieldPlot[equation: ODE, across: ODERange = Automatic, up: ODERange = Automatic] -> Drawing", "short lines with the slope of the solutions, and the solution through the start value", Machine, numbers::field)
        .ask(&["(slope field|direction field|slopefield|draw the slope field|draw a slope field|sketch the slope field|plot the slope field|draw the direction field|sketch the direction field|show the slope field|integral curves|slope field plot|plot slope field|draw slope field) (of|for|) [the] (differential equation|ode|) {equation} & [(from|for x from|x from)] [{across}]"])
        .examples(&[("Head[SlopeFieldPlot[{{Derivative[1][y][x] == x - y[x]}, y, x}]]", "Drawing"), ("Part[SlopeFieldPlot[{{Derivative[1][y][x] == x - y[x]}, y, x}], 1, 1, 2]", "{{-3.946667, -3.809524}, {-3.672381, -3.809524}}"), ("Part[SlopeFieldPlot[{{Derivative[1][y][x] == x - y[x]}, y, x}], 1, 448]", "{\"text\", {-2., -0.4}, \"-2\", \"dim\", 0}")]),
    Entry::run("ODEPlot[equation: ODE, across: ODERange = Automatic] -> Drawing", "the graph of the solution through the start values", Machine, numbers::graph)
        .ask(&["(plot|graph|draw|sketch|show|graph of|plot of) [the] (solution|solutions|solution curve|graph of the solution|solution of|solutions of|solution to|curve of|) (of|to|for|) [the] (differential equation|ode|equation|) {equation} & [(from|for x from|x from|between|for t from)] [{across}]"])
        .examples(&[("Head[ODEPlot[{{Derivative[2][y][x] + y[x] == 0, y[0] == 1, Derivative[1][y][0] == 0}, y, x}, {0, 10}]]", "Drawing"), ("Part[ODEPlot[{{Derivative[1][y][x] == x - y[x], y[0] == 1}, y, x}], 1, 1, 2, 1]", "{-2., 11.7781}"), ("Part[ODEPlot[{{Derivative[1][y][x] == x - y[x], y[0] == 1}, y, x}], 1, 4]", "{\"text\", {2., 0.32146}, \"2\", \"dim\", 0}")]),
    Entry::run("PhasePortraitPlot[equations: PlaneSystem, across: ODERange = Automatic, up: ODERange = Automatic] -> Drawing", "where the points of the plane move under two equations", Machine, plane::portrait)
        .ask(&["(phase portrait|phase plane|phase diagram|phase space|draw the phase portrait|sketch the phase portrait|plot the phase portrait|phase plot|trajectories|phase plane plot|vector field|draw the vector field|plot the vector field) (of|for|) [the] (system|equation|) {equations}"])
        .examples(&[("Head[PhasePortraitPlot[{{Derivative[1][x][t] == y[t], Derivative[1][y][t] == -x[t]}, {x, y}, t}]]", "Drawing"), ("Part[PhasePortraitPlot[{{Derivative[1][x][t] == y[t], Derivative[1][y][t] == -x[t]}, {x, y}, t}], 1, 1, 2]", "{{-2.733685, -2.913374}, {-2.913374, -2.733685}}"), ("Part[PhasePortraitPlot[{{Derivative[1][x][t] == y[t], Derivative[1][y][t] == -x[t]}, {x, y}, t}], 1, 719]", "{\"text\", {-2., -0.3}, \"-2\", \"dim\", 0}")]),
    Entry::run("SolutionCurves[solutions: List] -> Any", "the graphs of some solutions, with small whole numbers for the constants", Machine, numbers::curves)
        .examples(&[("SolutionCurves[{{y[x] -> C[1] E^x}}]", "Hold[Plot[{-2*E^x, -E^x, 0, E^x, 2*E^x}, {x, -3, 3}]]")]),
    // ---------- names of steps ----------
    Entry::rule("ODEKind", "the type of the equation", "e_", "e"),
    Entry::rule("ODEFormula", "solved with a formula", "e_", "e"),
    Entry::rule("ODEStep", "one step", "e_", "e"),
    Entry::rule("ODEEigen", "the eigenvalues of the matrix", "e_", "e"),
    // ---------- later ----------
    Entry::planned("PartialDifferentialSolve[equation: Text] -> Any", "partial differential equations: heat, wave, Laplace").ask(&["(heat equation|wave equation|laplace equation|partial differential equation|pde) {equation}"]),
    Entry::planned("DelayEquationSolve[equation: Text] -> Any", "equations in which an earlier value stands").ask(&["(delay differential equation|delay equation) {equation}"]),
    Entry::planned("BoundaryEigenvalues[equation: ODE] -> List", "for which numbers a boundary problem has solutions").ask(&["(eigenvalues of the boundary value problem|sturm-liouville problem|boundary eigenvalues) (of|for|) {equation}"]),
    Entry::planned("ODESymmetries[equation: ODE] -> List", "the symmetries of Lie, which lead to further solutions").ask(&["(lie symmetries|symmetries) of {equation}"]),
    Entry::planned("LiouvilleSolutions[equation: ODE] -> List", "the algorithm of Kovacic: does a linear equation of the second order have a formula at all?"),
    Entry::planned("MaxSteps -> Any", "option: how many steps at most"),
    Entry::planned("MaxStepSize -> Any", "option: how large a step may be"),
]);

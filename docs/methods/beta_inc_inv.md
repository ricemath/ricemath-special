# Methods of src/beta_inc_inv.rs

What each function calculates and what the code does. The code decides; the sources are in docs/bibliography/functions.toml.

## beta_inc_inv

Calculates x in [0, 1] with I_x(a, b) = p, the inverse of the regularized incomplete beta function, a > 0, b > 0, 0 <= p <= 1. p = 0 gives 0 and p = 1 gives 1.

Steps the code does: (1) work with the smaller tail: p <= 1/2 solves I_x(a, b) = p; else it solves I_y(b, a) = 1 - p and returns 1 - y. (2) Solve on the bracket [0, 1] for the relative residual I_x / target - 1 by Newton steps with the derivative x^(a-1) (1-x)^(b-1) / B(a, b), computed as exp((a-1) ln x + (b-1) ln_1p(-x) - ln B); a step that leaves the bracket is replaced by bisection (in ln x when the bracket spans more than a factor 4). Stop when a step is below 4 EPSILON x, or after 300 steps (NoConvergence). Sources named by the spec were not read.


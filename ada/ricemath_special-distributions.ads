--  Probability, tail and quantile functions of the chi-square, gamma,
--  Poisson, Student t, F, binomial and negative binomial distributions
--  (Rust module distributions). Ada port.

generic
   type Real is digits <>;
package Ricemath_Special.Distributions with
    SPARK_Mode => Off
    --  SPARK_Mode Off: float arithmetic and math functions on a generic type.
is

   package R is new Ricemath_Special.Results (Real);

   function Chi2_Cdf (X, K : Real) return R.Result;
   --  P(X <= x) = P(k/2, x/2). Units: none.
   --  Errors: Invalid_Input "k" (finite, above 0), then "x" (at least 0).

   function Chi2_Sf (X, K : Real) return R.Result;
   --  P(X > x) = Q(k/2, x/2); keeps a tiny tail. Errors: as Chi2_Cdf.

   function Chi_Square_Quantile (P, K : Real) return R.Result;
   --  The x with P(X <= x) = p. Errors: Invalid_Input "k", then "p" (in
   --  [0, 1]); No_Value at p = 1.

   function Chi_Square_Quantile_Upper (Q, K : Real) return R.Result;
   --  The x with P(X > x) = q. Errors: as Chi_Square_Quantile with "q";
   --  No_Value at q = 0.

   function Gamma_Dist_Cdf (X, Shape, Scale : Real) return R.Result;
   --  P(shape, x / scale). x and scale share one unit.
   --  Errors: Invalid_Input "shape", "scale", then "x" (at least 0).

   function Gamma_Dist_Sf (X, Shape, Scale : Real) return R.Result;
   --  Q(shape, x / scale). Errors: as Gamma_Dist_Cdf.

   function Gamma_Dist_Quantile (P, Shape, Scale : Real) return R.Result;
   --  scale * P^-1(shape, p), in the unit of scale. Errors: Invalid_Input
   --  "shape", "scale", "p"; No_Value on overflow.

   function Poisson_Cdf (K, Mean : Real) return R.Result;
   --  P(X <= k) = Q(k + 1, mean), whole k >= 0, mean >= 0.
   --  Errors: Invalid_Input "k", then "mean".

   function Poisson_Sf (K, Mean : Real) return R.Result;
   --  P(X > k) = P(k + 1, mean). Errors: as Poisson_Cdf.

   function Student_T_Sf (T, Df : Real) return R.Result;
   --  P(T > t). Errors: Invalid_Input "df" (above 0), then "t" (finite).

   function Student_T_Ppf (P, Df : Real) return R.Result;
   --  The t with P(T <= t) = p. Errors: Invalid_Input "df", then "p";
   --  No_Value at p = 0 and p = 1.

   function Student_T_Two_Sided_Quantile
     (Confidence, Df : Real) return R.Result;
   --  Student_T_Ppf ((1 + confidence) / 2, df). Errors: Invalid_Input "df",
   --  then "confidence" (in [0, 1]); No_Value at confidence = 1.

   function F_Quantile (P, D1, D2 : Real) return R.Result;
   --  The x with P(F <= x) = p. Errors: Invalid_Input "d1", "d2", "p";
   --  No_Value at p = 1.

   function F_Quantile_Upper (Q, D1, D2 : Real) return R.Result;
   --  The x with P(F > x) = q. Errors: as F_Quantile with "q"; No_Value at
   --  q = 0.

   function Binomial_Sf (K, N, P : Real) return R.Result;
   --  P(X > k) = I_p(k + 1, n - k), whole k and n >= 0. One below the
   --  support and zero at or above n. Errors: Invalid_Input "k", "n", "p".

   function Neg_Binomial_Cdf (K, R_Count, P : Real) return R.Result;
   --  P(X <= k) = I_p(r, k + 1): k failures before the r-th success.
   --  The argument R_Count is r. Errors: Invalid_Input "k", "r", "p".

end Ricemath_Special.Distributions;

--  The Riemann zeta and Hurwitz zeta functions of complex argument, the
--  Hardy function, the zeros of zeta on the critical line, the Stieltjes
--  constants and the Dirichlet L-functions (Rust module zeta_complex).
--  Ada port. A complex number is the pair Re, Im.

generic
   type Real is digits <>;
package Ricemath_Special.Zeta_Complex with
    SPARK_Mode => Off
    --  SPARK_Mode Off: float arithmetic and math functions on a generic type.
is

   package R is new Results (Real);

   type Complex_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Re, Im : Real := 0.0;

         when False =>
            Failure : Error;
      end case;
   end record;
   --  A complex value Re + i Im, or an error.

   type Dirichlet_Character is private;
   --  The character chi_q(., n) with the label of Conrey. No heap is used.

   type Character_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Chi : Dirichlet_Character;

         when False =>
            Failure : Error;
      end case;
   end record;
   --  A character, or an error.

   function Zeta_Complex (Re, Im : Real) return Complex_Result;
   --  zeta(s) for s = Re + i Im. Units: none. Valid for |Re| <= 200 and
   --  |Im| <= 10^4. The negative even integers give exactly 0.
   --  Errors: Invalid_Input "re" or "im" (not finite or out of range);
   --  No_Value at s = 1 and when the result does not fit the type.

   function Hurwitz_Zeta_Complex (Re, Im, A : Real) return Complex_Result;
   --  The sum of (n + a)^(-s) for n >= 0, continued analytically. Valid
   --  for 0 <= Re <= 200, |Im| <= 10^4 and 0 < A <= 1000. Units: none.
   --  Errors: Invalid_Input "a", "re" or "im"; No_Value at s = 1.

   function Riemann_Siegel_Theta (T : Real) return R.Result;
   --  theta(t) = Im ln Gamma(1/4 + i t/2) - (t/2) ln pi, in radians. Valid
   --  for |t| <= 10^6. Errors: Invalid_Input "t" (not finite or too large).

   function Hardy_Z (T : Real) return R.Result;
   --  Z(t) = Re (exp(i theta(t)) zeta(1/2 + i t)), real and even. Valid for
   --  |t| <= 10^6. Units: none. Errors: as Riemann_Siegel_Theta.

   function Gram_Point (N : Integer) return R.Result;
   --  The Gram point g_n, the solution of theta(t) = n pi with t > 6.3.
   --  Errors: Invalid_Input "n" unless -1 <= n <= 10001.

   function Zeta_Zero (N : Integer) return R.Result;
   --  The imaginary part t of the n-th zero 1/2 + i t of zeta, 1 <= n <=
   --  10000. Errors: Invalid_Input "n" out of range; No_Convergence when
   --  the count of sign changes in the Gram block does not agree with n.

   function Stieltjes_Gamma (K : Integer) return R.Result;
   --  The Stieltjes constant gamma_k, 0 <= k <= 20. Units: none.
   --  Errors: Invalid_Input "k" out of range.

   function Make_Character (Q, N : Integer) return Character_Result;
   --  The character chi_q(., n) of Conrey, 1 <= q <= 1000, gcd(n, q) = 1.
   --  Errors: Invalid_Input "q" or "n".

   function Value
     (Chi : Dirichlet_Character; M : Integer) return Complex_Result;
   --  chi(m) as a complex value; 0 when gcd(m, q) > 1. Always Ok.

   function Is_Principal (Chi : Dirichlet_Character) return Boolean;
   --  True for the principal character (n = 1).

   function Is_Even (Chi : Dirichlet_Character) return Boolean;
   --  True when chi(-1) = 1. The test is exact.

   function Order (Chi : Dirichlet_Character) return Natural;
   --  The smallest k with chi^k principal.

   function Conductor (Chi : Dirichlet_Character) return Natural;
   --  The smallest inducing modulus; 1 for the principal character.

   function Modulus (Chi : Dirichlet_Character) return Natural;
   --  The modulus q.

   function Dirichlet_L
     (Re, Im : Real; Chi : Dirichlet_Character) return Complex_Result;
   --  L(s, chi) for 0 <= Re <= 100 and |Im| <= 1000. At s = 1 and a
   --  character that is not principal the digamma form is used.
   --  Errors: Invalid_Input "re" or "im"; No_Value at the pole s = 1 of the
   --  principal character.

private

   type Part is record
      P, E, Pe, G, N : Natural := 0;
   end record;
   --  One prime power of the modulus: p^e = Pe, a primitive root G (odd p)
   --  and the label N modulo Pe.

   type Part_Array is array (1 .. 4) of Part;

   type Dirichlet_Character is record
      Q     : Positive := 1;
      N     : Natural := 1;
      Parts : Part_Array := [others => (1, 0, 1, 0, 0)];
      Count : Natural := 0;
      Den   : Long_Long_Integer := 1;
   end record;

end Ricemath_Special.Zeta_Complex;

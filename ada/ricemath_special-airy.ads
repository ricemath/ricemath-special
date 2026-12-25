--  Airy functions Ai, Ai', Bi, Bi' and their scaled forms, and the zeros
--  (Rust module airy), Ada port.

generic
   type Real is digits <>;
package Ricemath_Special.Airy with
    SPARK_Mode => Off
    --  SPARK_Mode Off: float arithmetic and math functions on a generic type.
is

   package R is new Results (Real);

   type Real_Array is array (Natural range <>) of Real;

   type Quad is record
      Ai, Aip, Bi, Bip : Real := 0.0;
   end record;
   --  The four functions at one point.

   function Airy_Ai (X : Real) return R.Result;
   --  Ai(x). Units: dimensionless. Errors: Invalid_Input "x" when x is NaN
   --  or infinite; No_Value when the result does not fit the type.

   function Airy_Aip (X : Real) return R.Result;
   --  Ai'(x). Errors: as Airy_Ai.

   function Airy_Bi (X : Real) return R.Result;
   --  Bi(x). Errors: as Airy_Ai.

   function Airy_Bip (X : Real) return R.Result;
   --  Bi'(x). Errors: as Airy_Ai.

   function Airy_Aie (X : Real) return R.Result;
   --  exp(2/3 x^1.5) Ai(x), x >= 0. Errors: Invalid_Input "x" when x is
   --  negative, NaN or infinite.

   function Airy_Aipe (X : Real) return R.Result;
   --  exp(2/3 x^1.5) Ai'(x), x >= 0. Errors: as Airy_Aie.

   function Airy_Bie (X : Real) return R.Result;
   --  exp(-2/3 x^1.5) Bi(x), x >= 0. Errors: as Airy_Aie.

   function Airy_Bipe (X : Real) return R.Result;
   --  exp(-2/3 x^1.5) Bi'(x), x >= 0. Errors: as Airy_Aie.

   procedure Airy (X : Real; Values : out Quad; Status : out R.Result);
   --  Ai, Ai', Bi and Bi' at x. Status.Ok is True on success (its Value is
   --  0). Errors: as Airy_Ai.

   procedure Airy_Scaled
     (X : Real; Values : out Quad; Status : out R.Result);
   --  The four scaled forms at x >= 0. Errors: as Airy_Aie.

   procedure Airy_Ai_Zeros (Values : out Real_Array; Status : out R.Result);
   --  The first Values'Length zeros of Ai, in decreasing order. Errors:
   --  Invalid_Input "out" when there are more than 100000 values;
   --  No_Convergence when Newton's method does not converge.

   procedure Airy_Aip_Zeros (Values : out Real_Array; Status : out R.Result);
   --  The zeros of Ai'. Errors: as Airy_Ai_Zeros.

   procedure Airy_Bi_Zeros (Values : out Real_Array; Status : out R.Result);
   --  The zeros of Bi. Errors: as Airy_Ai_Zeros.

   procedure Airy_Bip_Zeros (Values : out Real_Array; Status : out R.Result);
   --  The zeros of Bi'. Errors: as Airy_Ai_Zeros.

end Ricemath_Special.Airy;

--  Ports of functions of the Rust libm crate 0.2.16 (FreeBSD msun, Sun
--  Microsystems licence: see the notice in the body). They give the same bits
--  as the crate for Long_Float. The other functions are in a later row.

package Ricemath_Special.Libm
  with
    SPARK_Mode => Off
    --  SPARK_Mode Off: the code is float arithmetic and bit conversion.
is

   function Scalbn (X : Long_Float; N : Integer) return Long_Float;

   procedure Reduce_Log (F : Long_Float; S, Hfsq, R : out Long_Float);
   --  The shared polynomial step of Log and Log_1P.

   function Exp (X : Long_Float) return Long_Float;

   function Log (X : Long_Float) return Long_Float;

   function Exp_M1 (X : Long_Float) return Long_Float;

   function Log_1P (X : Long_Float) return Long_Float;

end Ricemath_Special.Libm;

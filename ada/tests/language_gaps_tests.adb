with AUnit.Assertions;
with Ricemath_Special.Bessel;
with Ricemath_Special.Extended;

procedure Language_Gaps_Tests with SPARK_Mode => Off is
   --  Float arithmetic and foreign calls are tested, not proved.
   package B is new Ricemath_Special.Bessel (Long_Float);
   package E is new Ricemath_Special.Extended (Long_Float);
begin
   --  Given integer order zero, when evaluated, then the scalar form agrees.
   AUnit.Assertions.Assert
     (B.Bessel_Jn (0, 1.0).Value = B.Bessel_J0 (1.0).Value, "Jn alias");
   AUnit.Assertions.Assert (E.Hyp1f1 (1.0, 1.0, 0.0).Ok, "M origin");
end Language_Gaps_Tests;

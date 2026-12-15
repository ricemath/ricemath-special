package body Ricemath_Special.Cf
  with SPARK_Mode => Off
is

   function Continued_Fraction
     (B0        : Real;
      Terms     : not null access function (J : Positive) return Pair;
      Max_Terms : Positive) return R.Result
   is
      Tiny  : constant Real := Real'Model_Small;
      F     : Real := (if B0 = 0.0 then Tiny else B0);
      C     : Real := F;
      D     : Real := 0.0;
      Ratio : Real;
   begin
      for J in 1 .. Max_Terms loop
         declare
            T : constant Pair := Terms (J);
         begin
            D := T.B + T.A * D;
            if D = 0.0 then
               D := Tiny;
            end if;
            C := T.B + T.A / C;
            if C = 0.0 then
               C := Tiny;
            end if;
            D := 1.0 / D;
            Ratio := C * D;
            F := F * Ratio;
            if abs (Ratio - 1.0) <= Real'Epsilon then
               return R.Success (F);
            end if;
         end;
      end loop;
      return
        R.Fail
          (No_Convergence_Error
             ("a continued fraction did not meet its stop rule within its"
              & " term limit"));
   end Continued_Fraction;

end Ricemath_Special.Cf;

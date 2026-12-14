--  The result of a function: a value or an error. Generic over the float type.

generic
   type Real is digits <>;
package Ricemath_Special.Results
  with SPARK_Mode => Off
  --  SPARK_Mode Off: the generic float type is not proved here.
is

   type Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Real := 0.0;
         when False =>
            Failure : Error;
      end case;
   end record;

   function Success (Item : Real) return Result
   is ((Ok => True, Value => Item));

   function Fail (Item : Error) return Result
   is ((Ok => False, Failure => Item));

end Ricemath_Special.Results;

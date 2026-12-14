with AUnit.Test_Cases;
with Ricemath_Tests;

package body Ricemath_Suite is

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
      Item   : constant AUnit.Test_Cases.Test_Case_Access :=
        new Ricemath_Tests.Test;
   begin
      Result.Add_Test (Item);
      return Result;
   end Suite;

end Ricemath_Suite;

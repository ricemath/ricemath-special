with AUnit.Assertions;
with Ada.Strings.Unbounded;
with Fixture_Reader;
with Ricemath_Special.Distributions;

procedure Distributions_Tests with SPARK_Mode => Off is
   --  Float arithmetic is tested, not proved.
   use Ricemath_Special;
   use Ada.Strings.Unbounded;

   package D is new Ricemath_Special.Distributions (Long_Float);

   function Call (Name : String; A, B, C : Long_Float) return D.R.Result is
   begin
      if Name = "chi2_cdf" then
         return D.Chi2_Cdf (A, B);
      elsif Name = "chi2_sf" then
         return D.Chi2_Sf (A, B);
      elsif Name = "chi_square_quantile" then
         return D.Chi_Square_Quantile (A, B);
      elsif Name = "chi_square_quantile_upper" then
         return D.Chi_Square_Quantile_Upper (A, B);
      elsif Name = "gamma_dist_cdf" then
         return D.Gamma_Dist_Cdf (A, B, C);
      elsif Name = "gamma_dist_sf" then
         return D.Gamma_Dist_Sf (A, B, C);
      elsif Name = "gamma_dist_quantile" then
         return D.Gamma_Dist_Quantile (A, B, C);
      elsif Name = "poisson_cdf" then
         return D.Poisson_Cdf (A, B);
      elsif Name = "poisson_sf" then
         return D.Poisson_Sf (A, B);
      elsif Name = "student_t_sf" then
         return D.Student_T_Sf (A, B);
      elsif Name = "student_t_ppf" then
         return D.Student_T_Ppf (A, B);
      elsif Name = "student_t_two_sided_quantile" then
         return D.Student_T_Two_Sided_Quantile (A, B);
      elsif Name = "f_quantile" then
         return D.F_Quantile (A, B, C);
      elsif Name = "f_quantile_upper" then
         return D.F_Quantile_Upper (A, B, C);
      elsif Name = "binomial_sf" then
         return D.Binomial_Sf (A, B, C);
      elsif Name = "neg_binomial_cdf" then
         return D.Neg_Binomial_Cdf (A, B, C);
      end if;
      AUnit.Assertions.Assert (False, "unknown function " & Name);
      return D.R.Success (0.0);
   end Call;

   function Field
     (Row : Fixture_Reader.Field_Vectors.Vector; I : Positive) return String
   is (To_String (Row (I)));

   function Number (S : String) return Long_Float
   is (if S = "-" then 0.5 else Fixture_Reader.Num (S));

   procedure Check (Good : Boolean; Why : String) is
   begin
      AUnit.Assertions.Assert (Good, Why);
   end Check;

   Data     : constant Fixture_Reader.Read_Result :=
     Fixture_Reader.Read ("tests/data/distributions/distributions.tsv");
   Seen     : Natural := 0;
   Failures : Natural := 0;
   First    : Unbounded_String;
begin
   --  Given the common distribution reference rows, when each function is
   --  replayed, then every value row meets its relative tolerance and every
   --  invalid row names its argument.
   --  Scenario: replay, distributions_tests.
   Check (Data.Ok, "fixture read");
   for Row of Data.Data.Rows loop
      declare
         Name : constant String := Field (Row, 1);
         Got  : constant D.R.Result :=
           Call
             (Name,
              Number (Field (Row, 2)),
              Number (Field (Row, 3)),
              Number (Field (Row, 4)));
         Bad  : Boolean := False;
      begin
         if Field (Row, 8) /= "-" then
            Bad :=
              Got.Ok
              or else Got.Failure.Kind /= Invalid_Input
              or else "InvalidInput_" & To_String (Got.Failure.Name)
                      /= Field (Row, 8);
         elsif not Got.Ok then
            Bad := True;
         else
            declare
               Want : constant Long_Float :=
                 Fixture_Reader.Num (Field (Row, 5));
               Tol  : constant Long_Float :=
                 Fixture_Reader.Num (Field (Row, 7));
               Err  : constant Long_Float :=
                 (if Want = 0.0
                  then abs Got.Value
                  else abs ((Got.Value - Want) / Want));
            begin
               Bad := Err > Tol;
               Seen := Seen + 1;
            end;
         end if;
         if Bad then
            Failures := Failures + 1;
            if Failures = 1 then
               First :=
                 To_Unbounded_String
                   (Name & " " & Field (Row, 2) & " " & Field (Row, 3));
            end if;
         end if;
      end;
   end loop;
   Check (Failures = 0, "replay: " & To_String (First));
   Check (Seen > 900, "value rows replayed" & Seen'Image);

   --  Given invalid arguments, then the error names the argument, and an
   --  infinite quantile is No_Value.
   declare
      A : constant D.R.Result := D.Chi2_Cdf (1.0, 0.0);
      B : constant D.R.Result := D.Poisson_Cdf (1.5, 2.0);
      C : constant D.R.Result := D.Student_T_Ppf (1.0, 5.0);
   begin
      Check
        (not A.Ok
         and then A.Failure.Kind = Invalid_Input
         and then To_String (A.Failure.Name) = "k",
         "chi2 k");
      Check (not B.Ok and then To_String (B.Failure.Name) = "k", "poisson k");
      Check (not C.Ok and then C.Failure.Kind = No_Value, "t at p = 1");
   end;

   --  Given known values, then the identities of the Rust tests hold.
   Check (D.Student_T_Ppf (0.5, 7.0).Value = 0.0, "t median");
   Check (D.Binomial_Sf (10.0, 10.0, 0.5).Value = 0.0, "binomial top");
   Check (D.Binomial_Sf (-1.0, 10.0, 0.5).Value = 1.0, "binomial below");
   Check
     (D.Student_T_Two_Sided_Quantile (0.95, 9.0).Value
      = D.Student_T_Ppf (0.975, 9.0).Value,
      "two sided");
end Distributions_Tests;

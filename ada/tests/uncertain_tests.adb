with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Special.Beta;
with Ricemath_Special.Beta_Inc_Inv;
with Ricemath_Special.Erfcx;
with Ricemath_Special.Gamma;
with Ricemath_Special.Gamma_Inv;
with Ricemath_Special.Gamma_Ratio;
with Ricemath_Special.Incomplete_Beta;
with Ricemath_Special.Incomplete_Gamma;
with Ricemath_Special.Erf_Inv;
with Ricemath_Special.Polygamma;
with Ricemath_Special.Struve;
with Ricemath_Special.Uncertain;

procedure Uncertain_Tests with SPARK_Mode => Off is
   --  Float arithmetic is tested, not proved.
   --  Scenarios of the feature "Ada uncertain calls": reference table, exact
   --  inputs, bad std_dev, near_limit, unavailable output, plain literals.

   Reference : constant String := "tests/data/uncertain_reference.tsv";

   package U is new Ricemath_Special.Uncertain (Long_Float);
   package G is new Ricemath_Special.Gamma (Long_Float);
   package Bf is new Ricemath_Special.Beta (G);
   package Ex is new Ricemath_Special.Erfcx (Long_Float);
   package Ib is new Ricemath_Special.Incomplete_Beta (G);
   package Ig is new Ricemath_Special.Incomplete_Gamma (G);
   package Bi is new Ricemath_Special.Beta_Inc_Inv (G, Ib);
   package Gi is new Ricemath_Special.Gamma_Inv (Long_Float);
   package Gr is new Ricemath_Special.Gamma_Ratio (G, Bf);
   package Pg is new Ricemath_Special.Polygamma (G);
   package Ei is new Ricemath_Special.Erf_Inv (Long_Float, Ex);
   package Sv is new Ricemath_Special.Struve (Long_Float);

   Names : constant String :=
     "beta,ln_beta,beta_inc_inv,erf,erfc,erfcx,dawson,gamma,ln_gamma,"
     & "gamma_p_inv,gamma_q_inv,gamma_ratio,pochhammer,beta_inc,gamma_p,"
     & "gamma_q,digamma,trigamma";
   --  The functions of the Ada package, comma separated.

   function Name_At (Position : Positive) return String is
      First : Positive := Names'First;
      Count : Positive := 1;
   begin
      for Index in Names'Range loop
         if Names (Index) = ',' then
            if Count = Position then
               return Names (First .. Index - 1);
            end if;
            Count := Count + 1;
            First := Index + 1;
         end if;
      end loop;
      return Names (First .. Names'Last);
   end Name_At;

   type Vec is array (1 .. 3) of Long_Float;

   type Plain_Result is record
      Ok   : Boolean;
      Item : Long_Float;
   end record;

   procedure Check (Good : Boolean; Why : String) is
   begin
      AUnit.Assertions.Assert (Good, Why);
   end Check;

   function Call (Name : String; V : Vec; Sd : Long_Float) return U.Result is
      M : constant array (1 .. 3) of U.Measured :=
        [(V (1), Sd), (V (2), Sd), (V (3), Sd)];
   begin
      if Name = "beta" then
         return U.Beta (M (1), M (2));
      elsif Name = "ln_beta" then
         return U.Ln_Beta (M (1), M (2));
      elsif Name = "beta_inc_inv" then
         return U.Beta_Inc_Inv (M (1), M (2), M (3));
      elsif Name = "erf" then
         return U.Erf (M (1));
      elsif Name = "erfc" then
         return U.Erfc (M (1));
      elsif Name = "erfcx" then
         return U.Erfcx (M (1));
      elsif Name = "dawson" then
         return U.Dawson (M (1));
      elsif Name = "gamma" then
         return U.Gamma (M (1));
      elsif Name = "ln_gamma" then
         return U.Ln_Gamma (M (1));
      elsif Name = "gamma_p_inv" then
         return U.Gamma_P_Inv (M (1), M (2));
      elsif Name = "gamma_q_inv" then
         return U.Gamma_Q_Inv (M (1), M (2));
      elsif Name = "gamma_ratio" then
         return U.Gamma_Ratio (M (1), M (2));
      elsif Name = "pochhammer" then
         return U.Pochhammer (M (1), M (2));
      elsif Name = "beta_inc" then
         return U.Beta_Inc (M (1), M (2), M (3));
      elsif Name = "gamma_p" then
         return U.Gamma_P (M (1), M (2));
      elsif Name = "gamma_q" then
         return U.Gamma_Q (M (1), M (2));
      elsif Name = "digamma" then
         return U.Digamma (M (1));
      elsif Name = "trigamma" then
         return U.Trigamma (M (1));
      end if;
      raise Program_Error with "unknown function " & Name;
   end Call;

   New_Names : constant String :=
     "erf_inv,erfc_inv,normal_quantile,normal_quantile_upper,"
     & "ln_normal_quantile,zeta,zetac,dilog,dirichlet_eta,struve_h0,"
     & "struve_h1,struve_l0,struve_l1,hurwitz_zeta,erfi,ln_erfc,normal_cdf,"
     & "ln_normal_cdf,ln_pochhammer,binomial,ln_binomial,beta_inc_c,"
     & "student_t_cdf,f_cdf,f_sf,expint_e1,expint_en,polygamma,binomial_cdf";
   --  The functions added later; the reference table replays them too.

   function Call_New
     (Name : String; V : Vec; Sd : Long_Float) return U.Result
   is
      M : constant array (1 .. 3) of U.Measured :=
        [(V (1), Sd), (V (2), Sd), (V (3), Sd)];
   begin
      if Name = "erf_inv" then
         return U.Erf_Inv (M (1));
      elsif Name = "erfc_inv" then
         return U.Erfc_Inv (M (1));
      elsif Name = "normal_quantile" then
         return U.Normal_Quantile (M (1));
      elsif Name = "normal_quantile_upper" then
         return U.Normal_Quantile_Upper (M (1));
      elsif Name = "ln_normal_quantile" then
         return U.Ln_Normal_Quantile (M (1));
      elsif Name = "zeta" then
         return U.Zeta (M (1));
      elsif Name = "zetac" then
         return U.Zetac (M (1));
      elsif Name = "dilog" then
         return U.Dilog (M (1));
      elsif Name = "dirichlet_eta" then
         return U.Dirichlet_Eta (M (1));
      elsif Name = "struve_h0" then
         return U.Struve_H0 (M (1));
      elsif Name = "struve_h1" then
         return U.Struve_H1 (M (1));
      elsif Name = "struve_l0" then
         return U.Struve_L0 (M (1));
      elsif Name = "struve_l1" then
         return U.Struve_L1 (M (1));
      elsif Name = "hurwitz_zeta" then
         return U.Hurwitz_Zeta (M (1), M (2));
      elsif Name = "erfi" then
         return U.Erfi (M (1));
      elsif Name = "ln_erfc" then
         return U.Ln_Erfc (M (1));
      elsif Name = "normal_cdf" then
         return U.Normal_Cdf (M (1));
      elsif Name = "ln_normal_cdf" then
         return U.Ln_Normal_Cdf (M (1));
      elsif Name = "ln_pochhammer" then
         return U.Ln_Pochhammer (M (1), M (2));
      elsif Name = "binomial" then
         return U.Binomial (M (1), M (2));
      elsif Name = "ln_binomial" then
         return U.Ln_Binomial (M (1), M (2));
      elsif Name = "beta_inc_c" then
         return U.Beta_Inc_C (M (1), M (2), M (3));
      elsif Name = "student_t_cdf" then
         return U.Student_T_Cdf (M (1), M (2));
      elsif Name = "f_cdf" then
         return U.F_Cdf (M (1), M (2), M (3));
      elsif Name = "f_sf" then
         return U.F_Sf (M (1), M (2), M (3));
      elsif Name = "expint_e1" then
         return U.Expint_E1 (M (1));
      elsif Name = "expint_en" then
         return U.Expint_En (Natural (V (1)), M (2));
      elsif Name = "polygamma" then
         return U.Polygamma (Natural (V (1)), M (2));
      elsif Name = "binomial_cdf" then
         return U.Binomial_Cdf (V (1), V (2), M (3));
      end if;
      raise Program_Error with "unknown function " & Name;
   end Call_New;

   function Plain (Name : String; V : Vec) return Plain_Result is
   begin
      if Name = "beta" then
         declare
            P : constant Bf.R.Result := Bf.Beta (V (1), V (2));
         begin
            return (Ok => P.Ok, Item => (if P.Ok then P.Value else 0.0));
         end;
      elsif Name = "ln_beta" then
         declare
            P : constant Bf.R.Result := Bf.Ln_Beta (V (1), V (2));
         begin
            return (Ok => P.Ok, Item => (if P.Ok then P.Value else 0.0));
         end;
      elsif Name = "beta_inc_inv" then
         declare
            P : constant Bi.R.Result := Bi.Beta_Inc_Inv (V (1), V (2), V (3));
         begin
            return (Ok => P.Ok, Item => (if P.Ok then P.Value else 0.0));
         end;
      elsif Name = "erf" then
         declare
            P : constant Ex.E.R.Result := Ex.E.Erf (V (1));
         begin
            return (Ok => P.Ok, Item => (if P.Ok then P.Value else 0.0));
         end;
      elsif Name = "erfc" then
         declare
            P : constant Ex.E.R.Result := Ex.E.Erfc (V (1));
         begin
            return (Ok => P.Ok, Item => (if P.Ok then P.Value else 0.0));
         end;
      elsif Name = "erfcx" then
         declare
            P : constant Ex.R.Result := Ex.Erfcx (V (1));
         begin
            return (Ok => P.Ok, Item => (if P.Ok then P.Value else 0.0));
         end;
      elsif Name = "dawson" then
         declare
            P : constant Ex.R.Result := Ex.Dawson (V (1));
         begin
            return (Ok => P.Ok, Item => (if P.Ok then P.Value else 0.0));
         end;
      elsif Name = "gamma" then
         declare
            P : constant G.R.Result := G.Gamma (V (1));
         begin
            return (Ok => P.Ok, Item => (if P.Ok then P.Value else 0.0));
         end;
      elsif Name = "ln_gamma" then
         declare
            P : constant G.R.Result := G.Ln_Gamma (V (1));
         begin
            return (Ok => P.Ok, Item => (if P.Ok then P.Value else 0.0));
         end;
      elsif Name = "gamma_p_inv" then
         declare
            P : constant Gi.R.Result := Gi.Gamma_P_Inv (V (1), V (2));
         begin
            return (Ok => P.Ok, Item => (if P.Ok then P.Value else 0.0));
         end;
      elsif Name = "gamma_q_inv" then
         declare
            P : constant Gi.R.Result := Gi.Gamma_Q_Inv (V (1), V (2));
         begin
            return (Ok => P.Ok, Item => (if P.Ok then P.Value else 0.0));
         end;
      elsif Name = "gamma_ratio" then
         declare
            P : constant Gr.R.Result := Gr.Gamma_Ratio (V (1), V (2));
         begin
            return (Ok => P.Ok, Item => (if P.Ok then P.Value else 0.0));
         end;
      elsif Name = "pochhammer" then
         declare
            P : constant Gr.R.Result := Gr.Pochhammer (V (1), V (2));
         begin
            return (Ok => P.Ok, Item => (if P.Ok then P.Value else 0.0));
         end;
      elsif Name = "beta_inc" then
         declare
            P : constant Ib.R.Result := Ib.Beta_Inc (V (1), V (2), V (3));
         begin
            return (Ok => P.Ok, Item => (if P.Ok then P.Value else 0.0));
         end;
      elsif Name = "gamma_p" then
         declare
            P : constant Ig.R.Result := Ig.Gamma_P (V (1), V (2));
         begin
            return (Ok => P.Ok, Item => (if P.Ok then P.Value else 0.0));
         end;
      elsif Name = "gamma_q" then
         declare
            P : constant Ig.R.Result := Ig.Gamma_Q (V (1), V (2));
         begin
            return (Ok => P.Ok, Item => (if P.Ok then P.Value else 0.0));
         end;
      elsif Name = "digamma" then
         declare
            P : constant Pg.R.Result := Pg.Digamma (V (1));
         begin
            return (Ok => P.Ok, Item => (if P.Ok then P.Value else 0.0));
         end;
      elsif Name = "trigamma" then
         declare
            P : constant Pg.R.Result := Pg.Trigamma (V (1));
         begin
            return (Ok => P.Ok, Item => (if P.Ok then P.Value else 0.0));
         end;
      end if;
      raise Program_Error with "unknown function " & Name;
   end Plain;

   use type U.Note_Kind;

   function Known (Name : String) return Boolean is
   begin
      return Ada.Strings.Fixed.Index (',' & Names & ',', ',' & Name & ',') > 0;
   end Known;

   function Known_New (Name : String) return Boolean is
   begin
      return
        Ada.Strings.Fixed.Index (',' & New_Names & ',', ',' & Name & ',') > 0;
   end Known_New;

   function Has (Text, Part : String) return Boolean
   is (Ada.Strings.Fixed.Index (Text, Part) > 0);

   function Count_Parts (Text : String) return Natural is
      Total : Natural := 1;
   begin
      for Char of Text loop
         if Char = '|' then
            Total := Total + 1;
         end if;
      end loop;
      return Total;
   end Count_Parts;

   function Part (Text : String; Index : Positive) return Long_Float is
      First : Positive := Text'First;
      Count : Positive := 1;
   begin
      for Position in Text'Range loop
         if Text (Position) = '|' then
            if Count = Index then
               return Long_Float'Value (Text (First .. Position - 1));
            end if;
            Count := Count + 1;
            First := Position + 1;
         end if;
      end loop;
      return Long_Float'Value (Text (First .. Text'Last));
   end Part;

   function Lead (Name : String) return Natural
   is (if Name = "binomial_cdf"
       then 2
       elsif Name = "expint_en" or else Name = "polygamma"
       then 1
       else 0);
   --  Exact leading arguments of the reference row (no gradient entry).

   procedure Check_Reference is
      --  Scenario "reference table".
      File : Ada.Text_IO.File_Type;
      Rows : Natural := 0;
      Suffix : constant String := "_propagate";
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Reference);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
            Tab1 : Natural := 0;
            Tab2 : Natural := 0;
            Tab3 : Natural := 0;
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#' then
               for Position in Line'Range loop
                  if Line (Position) = ASCII.HT then
                     if Tab1 = 0 then
                        Tab1 := Position;
                     elsif Tab2 = 0 then
                        Tab2 := Position;
                     elsif Tab3 = 0 then
                        Tab3 := Position;
                     end if;
                  end if;
               end loop;
               declare
                  Full : constant String := Line (Line'First .. Tab1 - 1);
                  Args : constant String := Line (Tab1 + 1 .. Tab2 - 1);
                  Want : constant String := Line (Tab2 + 1 .. Tab3 - 1);
                  Grad : constant String := Line (Tab3 + 1 .. Line'Last);
               begin
                  if Full'Length > Suffix'Length
                    and then Full (Full'Last - Suffix'Length + 1 .. Full'Last)
                             = Suffix
                    and then
                      (Known (Full (Full'First .. Full'Last - 10))
                       or else Known_New (Full (Full'First .. Full'Last - 10)))
                  then
                     declare
                        Name  : constant String :=
                          Full (Full'First .. Full'Last - 10);
                        Skip  : constant Natural :=
                          Lead (Full (Full'First .. Full'Last - 10));
                        Count : constant Positive :=
                          Count_Parts (Args) - Skip;
                        V     : Vec := [others => 0.0];
                     begin
                        for K in 1 .. Count + Skip loop
                           V (K) := Part (Args, K);
                        end loop;
                        declare
                           Got : constant U.Result :=
                             (if Known (Name)
                              then Call (Name, V, 0.01)
                              else Call_New (Name, V, 0.01));
                           Value : constant Long_Float := Part (Want, 1);
                        begin
                           Check (Got.Ok, Name & " " & Args & " runs");
                           Check
                             (abs (U.Value (Got.Item) - Value)
                              <= 1.0E-12 * abs Value + 1.0E-300,
                              Name & " " & Args & " value");
                           Check (Got.Item.Count = Count, Name & " count");
                           for K in 1 .. Count loop
                              declare
                                 D : constant Long_Float :=
                                   Part (Grad, K + Skip);
                              begin
                                 Check
                                   (abs (Got.Item.Gradient (K) - D)
                                    <= 1.0E-9 * abs D + 1.0E-300,
                                    Name & " " & Args & " gradient");
                              end;
                           end loop;
                           Check
                             (U.Std_Dev (Got.Item) >= 0.0,
                              Name & " std_dev is not negative");
                           Rows := Rows + 1;
                        end;
                     end;
                  end if;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Check (Rows >= 60, "the reference rows were replayed");
   end Check_Reference;

   procedure Check_Exact is
      --  Scenario "exact inputs".
      Points : constant array (1 .. 4) of Vec :=
        [[2.5, 3.5, 0.4], [1.5, 0.75, 0.6], [0.7, 2.0, 0.3], [6.0, 1.5, 0.5]];
   begin
      for Number in 1 .. 18 loop
         for V of Points loop
            declare
               Name : constant String := Name_At (Number);
               P : constant Plain_Result := Plain (Name, V);
               R : constant U.Result := Call (Name, V, 0.0);
            begin
               if P.Ok then
                  Check (R.Ok, Name & " exact call runs");
                  Check (U.Std_Dev (R.Item) = 0.0, Name & " std_dev 0");
                  Check
                    (U.Value (R.Item) = P.Item
                     and then
                       Long_Float'Copy_Sign (1.0, U.Value (R.Item))
                       = Long_Float'Copy_Sign (1.0, P.Item),
                     Name & " value has the plain bits");
               end if;
            end;
         end loop;
      end loop;
   end Check_Exact;

   function Divide (A, B : Long_Float) return Long_Float is (A / B);
   pragma Inline_Always (Divide);

   procedure Check_Bad_Std_Dev is
      --  Scenario "bad std_dev".
      Zero : constant Long_Float := Divide (0.0, 1.0);
      Bad  : constant array (1 .. 3) of Long_Float :=
        [-1.0, Divide (1.0, Zero), Divide (Zero, Zero)];
   begin
      for Value of Bad loop
         declare
            R : constant U.Result := U.Erf ((0.5, Value));
         begin
            Check (not R.Ok, "bad std_dev is an error");
            Check
              (Has (Ricemath_Special.Display (R.Failure), "std_dev"),
               "the error names std_dev");
         end;
      end loop;
   end Check_Bad_Std_Dev;

   procedure Check_Near_Limit is
      --  Scenario "near_limit": a range limit within 2 std_dev.
      R : constant U.Result := U.Gamma_P_Inv ((2.0, 0.0), (0.995, 0.01));
   begin
      Check (R.Ok, "near_limit is not a failure");
      Check (R.Item.Note.Kind = U.Near_Limit, "the note is near_limit");
      Check (Has (U.Image (R.Item.Note), "near_limit: p"), "note names p");
      Check (Has (U.Image (R.Item), "near_limit"), "Image shows the note");
      Check (U.Std_Dev (R.Item) >= 0.0, "the full result is returned");
   end Check_Near_Limit;

   procedure Check_New_Warnings is
      --  Scenario "near_limit and unavailable of the added forms": same
      --  notes as the Rust core.
      Near : constant U.Result := U.Erf_Inv ((0.995, 0.01));
      Pole : constant U.Result := U.Zeta ((1.01, 0.01));
      Pole2 : constant U.Result := U.Dilog ((1.0, 0.01));
   begin
      Check (Near.Ok, "Erf_Inv near the limit is not a failure");
      Check (Near.Item.Note.Kind = U.Near_Limit, "Erf_Inv note near_limit");
      Check
        (Has (U.Image (Near.Item.Note), "near_limit: "), "note names input");
      Check (not Pole.Ok, "Zeta at the pole is an error");
      Check
        (Has (Ricemath_Special.Display (Pole.Failure), "unavailable"),
         "Zeta at the pole gives the reason");
      Check (not Pole2.Ok, "Dilog at 1 is an error, as in the Rust core");
   end Check_New_Warnings;

   procedure Check_Unavailable is
      --  Scenario "jump unavailable": a pole within 2 std_dev.
      R : constant U.Result := U.Gamma ((-0.02, 0.01));
      Raised : Boolean := False;
      Hand : U.Measured_Result;
   begin
      Check (not R.Ok, "a function with no output left is an error");
      Check
        (Has (Ricemath_Special.Display (R.Failure), "unavailable"),
         "the error gives the reason");
      Hand.Note :=
        (Kind   => U.Unavailable,
         Input  => Ricemath_Special.To_Text (""),
         Reason => Ricemath_Special.To_Text ("slope jump"));
      begin
         Hand.Number := U.Value (Hand);
      exception
         when U.Unavailable_Output =>
            Raised := True;
      end;
      Check (Raised, "reading an unavailable value raises");
      Check (Has (U.Image (Hand), "unavailable: slope jump"), "Image text");
   end Check_Unavailable;

   procedure Check_Float is
      --  The Float instance builds and answers like the plain call.
      package Uf is new Ricemath_Special.Uncertain (Float);
      R : constant Uf.Result := Uf.Erf ((0.5, 0.0));
   begin
      Check (R.Ok and then Uf.Std_Dev (R.Item) = 0.0, "Float instance");
   end Check_Float;

   procedure Check_Plain_Literals is
      --  Scenario "plain literals compile": both forms in one scope, with no
      --  qualified expression.
      use G;
      use U;
      Plain_Call : constant G.R.Result := Gamma (2.5);
      Meas_Call  : constant U.Result := Gamma ((2.5, 0.1));
   begin
      Check (Plain_Call.Ok and then Meas_Call.Ok, "both calls run");
      Check
        (Plain_Call.Value = U.Value (Meas_Call.Item),
         "plain and measured values have the same bits");
   end Check_Plain_Literals;

   procedure Check_Page is
      --  Scenario "user page": the plain call comes first, the measured
      --  section is later and has its own heading.
      File    : Ada.Text_IO.File_Type;
      Seen    : Boolean := False;
      Plain_Sentence : Boolean := False;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "docs/ada.md");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line = "## Measured numbers" then
               Seen := True;
            elsif Seen and then Has (Line, "Plain calls do not change.") then
               Plain_Sentence := True;
            elsif not Seen then
               Check
                 (not Has (Line, "ncertain"),
                  "the plain part of the page has no word about uncertainty");
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Check (Seen, "the page has the measured section");
      Check (Plain_Sentence, "the page says that plain calls do not change");
   end Check_Page;

   procedure Check_One
     (Plain_Ok   : Boolean;
      Plain_Item : Long_Float;
      Measured   : U.Result;
      Sd         : Long_Float;
      Why        : String) is
   begin
      Check (Plain_Ok and then Measured.Ok, Why & ": both calls succeed");
      Check
        (Plain_Item = U.Value (Measured.Item),
         Why & ": same bits as the plain call");
      Check
        (Measured.Item.Count = 1
         and then
           abs (Measured.Item.Gradient (1) * Sd)
           = U.Std_Dev (Measured.Item),
         Why & ": one input, deviation is |gradient| * sd");
   end Check_One;

   procedure Check_New_Overloads is
      --  Scenario "added overloads": value bits equal the plain call; the
      --  deviation follows the gradient (one input, no correlation).
      Sd : constant Long_Float := 0.01;
      P_Erf_Inv : constant Ei.R.Result := Ei.Erf_Inv (0.3);
      M_Erf_Inv : constant U.Result := U.Erf_Inv ((0.3, Sd));
      P_Erfc_Inv : constant Ei.R.Result := Ei.Erfc_Inv (0.3);
      M_Erfc_Inv : constant U.Result := U.Erfc_Inv ((0.3, Sd));
      P_Normal_Quantile : constant Ei.R.Result := Ei.Normal_Quantile (0.3);
      M_Normal_Quantile : constant U.Result := U.Normal_Quantile ((0.3, Sd));
      P_Nq_Upper : constant Ei.R.Result := Ei.Normal_Quantile_Upper (0.3);
      M_Nq_Upper : constant U.Result := U.Normal_Quantile_Upper ((0.3, Sd));
      P_Ln_Nq : constant Ei.R.Result := Ei.Ln_Normal_Quantile (-1.0);
      M_Ln_Nq : constant U.Result := U.Ln_Normal_Quantile ((-1.0, Sd));
      P_Zeta : constant Pg.R.Result := Pg.Zeta (3.0);
      M_Zeta : constant U.Result := U.Zeta ((3.0, Sd));
      P_Zetac : constant Pg.R.Result := Pg.Zetac (3.0);
      M_Zetac : constant U.Result := U.Zetac ((3.0, Sd));
      P_Dilog : constant Pg.R.Result := Pg.Dilog (0.5);
      M_Dilog : constant U.Result := U.Dilog ((0.5, Sd));
      P_Dirichlet_Eta : constant Pg.R.Result := Pg.Dirichlet_Eta (2.0);
      M_Dirichlet_Eta : constant U.Result := U.Dirichlet_Eta ((2.0, Sd));
      P_Struve_H0 : constant Sv.R.Result := Sv.Struve_H0 (1.5);
      M_Struve_H0 : constant U.Result := U.Struve_H0 ((1.5, Sd));
      P_Struve_H1 : constant Sv.R.Result := Sv.Struve_H1 (1.5);
      M_Struve_H1 : constant U.Result := U.Struve_H1 ((1.5, Sd));
      P_Struve_L0 : constant Sv.R.Result := Sv.Struve_L0 (1.5);
      M_Struve_L0 : constant U.Result := U.Struve_L0 ((1.5, Sd));
      P_Struve_L1 : constant Sv.R.Result := Sv.Struve_L1 (1.5);
      M_Struve_L1 : constant U.Result := U.Struve_L1 ((1.5, Sd));
      P_Hurwitz_Zeta : constant Pg.R.Result := Pg.Hurwitz_Zeta (2.5, 1.5);
      M_Hurwitz_Zeta : constant U.Result :=
        U.Hurwitz_Zeta ((2.5, Sd), (1.5, Sd));
   begin
      Check_One
        (P_Erf_Inv.Ok,
         (if P_Erf_Inv.Ok then P_Erf_Inv.Value else 0.0),
         M_Erf_Inv,
         Sd,
         "Erf_Inv");
      Check_One
        (P_Erfc_Inv.Ok,
         (if P_Erfc_Inv.Ok then P_Erfc_Inv.Value else 0.0),
         M_Erfc_Inv,
         Sd,
         "Erfc_Inv");
      Check_One
        (P_Normal_Quantile.Ok,
         (if P_Normal_Quantile.Ok then P_Normal_Quantile.Value else 0.0),
         M_Normal_Quantile,
         Sd,
         "Normal_Quantile");
      Check_One
        (P_Nq_Upper.Ok,
         (if P_Nq_Upper.Ok then P_Nq_Upper.Value else 0.0),
         M_Nq_Upper,
         Sd,
         "Normal_Quantile_Upper");
      Check_One
        (P_Ln_Nq.Ok,
         (if P_Ln_Nq.Ok then P_Ln_Nq.Value else 0.0),
         M_Ln_Nq,
         Sd,
         "Ln_Normal_Quantile");
      Check_One
        (P_Zeta.Ok,
         (if P_Zeta.Ok then P_Zeta.Value else 0.0),
         M_Zeta,
         Sd,
         "Zeta");
      Check_One
        (P_Zetac.Ok,
         (if P_Zetac.Ok then P_Zetac.Value else 0.0),
         M_Zetac,
         Sd,
         "Zetac");
      Check_One
        (P_Dilog.Ok,
         (if P_Dilog.Ok then P_Dilog.Value else 0.0),
         M_Dilog,
         Sd,
         "Dilog");
      Check_One
        (P_Dirichlet_Eta.Ok,
         (if P_Dirichlet_Eta.Ok then P_Dirichlet_Eta.Value else 0.0),
         M_Dirichlet_Eta,
         Sd,
         "Dirichlet_Eta");
      Check_One
        (P_Struve_H0.Ok,
         (if P_Struve_H0.Ok then P_Struve_H0.Value else 0.0),
         M_Struve_H0,
         Sd,
         "Struve_H0");
      Check_One
        (P_Struve_H1.Ok,
         (if P_Struve_H1.Ok then P_Struve_H1.Value else 0.0),
         M_Struve_H1,
         Sd,
         "Struve_H1");
      Check_One
        (P_Struve_L0.Ok,
         (if P_Struve_L0.Ok then P_Struve_L0.Value else 0.0),
         M_Struve_L0,
         Sd,
         "Struve_L0");
      Check_One
        (P_Struve_L1.Ok,
         (if P_Struve_L1.Ok then P_Struve_L1.Value else 0.0),
         M_Struve_L1,
         Sd,
         "Struve_L1");
      Check
        (P_Hurwitz_Zeta.Ok and then M_Hurwitz_Zeta.Ok,
         "Hurwitz_Zeta: both calls succeed");
      Check
        (P_Hurwitz_Zeta.Value = U.Value (M_Hurwitz_Zeta.Item),
         "Hurwitz_Zeta: same bits as the plain call");
      Check
        (M_Hurwitz_Zeta.Item.Count = 2
         and then U.Std_Dev (M_Hurwitz_Zeta.Item) > 0.0,
         "Hurwitz_Zeta: two inputs");
   end Check_New_Overloads;

   generic
      type Real is digits <>;
   procedure Check_Bessel_Forms;

   procedure Check_Bessel_Forms is
      package M is new Ricemath_Special.Uncertain (Real);
      type Operation is access function (Nu, X : M.Measured) return M.Result;
      Operations : constant array (1 .. 6) of Operation :=
        [M.Bessel_J_Nu'Access,
         M.Bessel_Y_Nu'Access,
         M.Bessel_I_Nu'Access,
         M.Bessel_K_Nu'Access,
         M.Bessel_I_Nu_Scaled'Access,
         M.Bessel_K_Nu_Scaled'Access];
      Nu         : constant M.Measured := (0.5, 0.0);
      H          : constant Real := 0.01;
   begin
      --  Given exact order and measured x, when each binding is called,
      --  then spread follows the numerical slope and exact inputs stay exact.
      for Op of Operations loop
         declare
            Y          : constant M.Result := Op (Nu, (1.0, H));
            Exact      : constant M.Result := Op (Nu, (1.0, 0.0));
            Left       : constant M.Result := Op (Nu, (1.0 - H, 0.0));
            Right      : constant M.Result := Op (Nu, (1.0 + H, 0.0));
            Bad_Order  : constant M.Result := Op ((0.5, H), (1.0, H));
            Bad_Spread : constant M.Result := Op (Nu, (1.0, -H));
            Bad_X      : constant M.Result := Op (Nu, (-1.0, H));
            Bad_Nu     : constant M.Result := Op ((201.0, 0.0), (1.0, H));
            Slope      : Real;
         begin
            Check
              (Y.Ok and Exact.Ok and Left.Ok and Right.Ok,
               "Bessel: supported inputs succeed");
            Check (Y.Item.Count = 0, "Bessel: no gradient from C _u");
            Check
              (M.Value (Y.Item) = M.Value (Exact.Item),
               "Bessel: deviation preserves nominal value");
            Check
              (M.Std_Dev (Exact.Item) = 0.0,
               "Bessel: exact x has zero spread");
            Slope :=
              abs ((M.Value (Right.Item) - M.Value (Left.Item)) / (2.0 * H));
            Check
              (abs (M.Std_Dev (Y.Item) - Slope * H) <= 0.001 * Slope * H,
               "Bessel: spread follows numerical slope");
            Check
              (not Bad_Order.Ok
               and not Bad_Spread.Ok
               and not Bad_X.Ok
               and not Bad_Nu.Ok,
               "Bessel: invalid order, x, or deviation fails");
            Check
              (Ricemath_Special.To_String (Bad_Spread.Failure.Name)
               = "std_dev",
               "Bessel: error field is preserved");
         end;
      end loop;
      --  Given the derivative boundary x = 0, when J is called,
      --  then the unsupported uncertainty result stays an Ada error value.
      declare
         Y : constant M.Result := M.Bessel_J_Nu (Nu, (0.0, 0.1));
      begin
         Check (not Y.Ok, "Bessel: derivative boundary is an error value");
      end;
   end Check_Bessel_Forms;

   procedure Check_Bessel_Float is new Check_Bessel_Forms (Float);
   procedure Check_Bessel_Long_Float is new Check_Bessel_Forms (Long_Float);

   generic
      type Real is digits <>;
   procedure Check_Newer_Dispatch;

   procedure Check_Newer_Dispatch is
      package M is new Ricemath_Special.Uncertain (Real);
      type Operation is access function (X : M.Measured) return M.Result;
      Operations : constant array (1 .. 16) of Operation :=
        [M.Sin_Integral'Access,
         M.Cos_Integral'Access,
         M.Sinh_Integral'Access,
         M.Cosh_Integral'Access,
         M.Fresnel_C'Access,
         M.Fresnel_S'Access,
         M.Expint_Ei'Access,
         M.Expint_Ei_Scaled'Access,
         M.Expint_Ein'Access,
         M.Log_Integral'Access,
         M.Log_Integral_Offset'Access,
         M.Logit'Access,
         M.Expit'Access,
         M.Exprel'Access,
         M.Log1pexp'Access,
         M.Sinc'Access];
      H : constant Real := 0.001;
   begin
      --  Given each moved dispatch branch, when exact and measured inputs
      --  are called, then the value is preserved and spread follows slope.
      for Index in Operations'Range loop
         declare
            Op    : constant Operation := Operations (Index);
            X     : constant Real := (if Index in 10 .. 11 then 3.0 else 0.5);
            Y     : constant M.Result := Op ((X, H));
            Exact : constant M.Result := Op ((X, 0.0));
            Left  : constant M.Result := Op ((X - H, 0.0));
            Right : constant M.Result := Op ((X + H, 0.0));
            Slope : Real;
         begin
            Check
              (Y.Ok and Exact.Ok and Left.Ok and Right.Ok,
               "newer dispatch: supported inputs succeed" & Index'Image);
            Check
              (M.Value (Y.Item) = M.Value (Exact.Item)
               and M.Std_Dev (Exact.Item) = 0.0
               and Y.Item.Count = 1,
               "newer dispatch: exact value and one gradient");
            Slope :=
              abs ((M.Value (Right.Item) - M.Value (Left.Item)) / (2.0 * H));
            Check
              (abs (M.Std_Dev (Y.Item) - Slope * H) <= 0.001 * Slope * H,
               "newer dispatch: spread follows numerical slope");
         end;
      end loop;
      declare
         Y : constant M.Result := M.Xlogy ((0.5, H), (1.0, H));
      begin
         Check (Y.Ok, "newer dispatch: binary xlogy succeeds");
         Check
           (M.Value (Y.Item) = 0.0
            and Y.Item.Count = 2
            and abs (M.Std_Dev (Y.Item) - 0.5 * H) <= H * 0.001,
            "newer dispatch: xlogy value, gradient count and spread");
      end;
   end Check_Newer_Dispatch;

   procedure Check_Newer_Float is new Check_Newer_Dispatch (Float);
   procedure Check_Newer_Long_Float is new Check_Newer_Dispatch (Long_Float);

begin
   Check_Newer_Float;
   Check_Newer_Long_Float;
   Check_Bessel_Float;
   Check_Bessel_Long_Float;
   Check_New_Overloads;
   Check_Plain_Literals;
   Check_Float;
   Check_Reference;
   Check_Exact;
   Check_Bad_Std_Dev;
   Check_Near_Limit;
   Check_Unavailable;
   Check_New_Warnings;
   Check_Page;
end Uncertain_Tests;

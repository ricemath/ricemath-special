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
      for Pos
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 16051 bytes)

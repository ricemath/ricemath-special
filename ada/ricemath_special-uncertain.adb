with Interfaces.C;
with Ricemath_Special.Gamma;
with Ricemath_Special.Beta;
with Ricemath_Special.Erfcx;
with Ricemath_Special.Incomplete_Beta;
with Ricemath_Special.Incomplete_Gamma;
with Ricemath_Special.Beta_Inc_Inv;
with Ricemath_Special.Gamma_Inv;
with Ricemath_Special.Gamma_Ratio;
with Ricemath_Special.Polygamma;
with Ricemath_Special.Erf_Inv;
with Ricemath_Special.Struve;
with Ricemath_Special.Fresnel_Trig;
with Ricemath_Special.Expint_Ei;
with Ricemath_Special.Stable;
with Ricemath_Special.Uncertain_C;

package body Ricemath_Special.Uncertain
  with SPARK_Mode => Off
is

   use type Interfaces.C.int;
   use Ricemath_Special.Uncertain_C;

   package G is new Ricemath_Special.Gamma (Real);
   package Bf is new Ricemath_Special.Beta (G);
   package Ex is new Ricemath_Special.Erfcx (Real);
   package Ib is new Ricemath_Special.Incomplete_Beta (G);
   package Ig is new Ricemath_Special.Incomplete_Gamma (G);
   package Bi is new Ricemath_Special.Beta_Inc_Inv (G, Ib);
   package Gi is new Ricemath_Special.Gamma_Inv (Real);
   package Gr is new Ricemath_Special.Gamma_Ratio (G, Bf);
   package Pg is new Ricemath_Special.Polygamma (G);
   package Ei is new Ricemath_Special.Erf_Inv (Real, Ex);
   package Sv is new Ricemath_Special.Struve (Real);
   package Ft is new Ricemath_Special.Fresnel_Trig (Real);
   package Xe is new Ricemath_Special.Expint_Ei (Real);
   package Sb is new Ricemath_Special.Stable (Real);

   Nothing : constant Error := No_Value_Error ("");

   function Clip (Item : String) return String
   is (if Item'Length > Max_Text
       then Item (Item'First .. Item'First + Max_Text - 1)
       else Item);

   function Image (Item : Note) return String is
   begin
      case Item.Kind is
         when None        =>
            return "";

         when Near_Limit  =>
            if Item.Input.Length = 0 then
               return "near_limit";
            end if;
            return "near_limit: " & To_String (Item.Input);

         when Unavailable =>
            return "unavailable: " & To_String (Item.Reason);
      end case;
   end Image;

   function Value (Item : Measured_Result) return Real is
   begin
      if Item.Note.Kind = Unavailable then
         raise Unavailable_Output with Image (Item.Note);
      end if;
      return Item.Number;
   end Value;

   function Std_Dev (Item : Measured_Result) return Real is
   begin
      if Item.Note.Kind = Unavailable then
         raise Unavailable_Output with Image (Item.Note);
      end if;
      return Item.Spread;
   end Std_Dev;

   function Image (Item : Measured_Result) return String is
      Text_Note : constant String := Image (Item.Note);
   begin
      if Item.Note.Kind = Unavailable then
         return Text_Note;
      end if;
      declare
         Head : constant String :=
           Real'Image (Item.Number) & " +/- " & Real'Image (Item.Spread);
      begin
         if Text_Note'Length = 0 then
            return Head;
         end if;
         return Head & " (" & Text_Note & ")";
      end;
   end Image;

   function Name_At (Names : String; Position : Positive) return String;

   function Name_At (Names : String; Position : Positive) return String is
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
      if Count = Position then
         return Names (First .. Names'Last);
      end if;
      return "";
   end Name_At;

   type Measured_Array is array (Positive range <>) of Measured;

   function Finish
     (Id         : Ricemath_Special.Uncertain_C.Function_Id;
      Names      : String;
      Input      : Measured_Array;
      Plain_Ok   : Boolean;
      Plain_Item : Real;
      Plain_Fail : Error;
      Extra_1    : Interfaces.C.double := 0.0;
      Extra_2    : Interfaces.C.double := 0.0) return Result;

   function Finish
     (Id         : Ricemath_Special.Uncertain_C.Function_Id;
      Names      : String;
      Input      : Measured_Array;
      Plain_Ok   : Boolean;
      Plain_Item : Real;
      Plain_Fail : Error;
      Extra_1    : Interfaces.C.double := 0.0;
      Extra_2    : Interfaces.C.double := 0.0) return Result
   is
      C_In     : C_Measured_Array (Input'Range);
      C_Output : C_Out;
      C_Grad   : C_Gradient := [others => 0.0];
      Detail   : C_Detail;
      Status   : Interfaces.C.int;
      Item     : Measured_Result;
   begin
      for Index in Input'Range loop
         C_In (Index) :=
           (Value   => Interfaces.C.double (Long_Float (Input (Index).Value)),
            Std_Dev =>
              Interfaces.C.double (Long_Float (Input (Index).Std_Dev)));
      end loop;
      Status := Call (Id, C_In, C_Output, C_Grad, Detail, Extra_1, Extra_2);
      if Status /= 0 then
         declare
            Field  : constant String :=
              Clip (Interfaces.C.To_Ada (Detail.Field));
            Reason : constant String :=
              Clip (Interfaces.C.To_Ada (Detail.Reason));
         begin
            case Status mod 256 is
               when 1      =>
                  return
                    (Ok      => False,
                     Failure => Invalid_Input_Error (Field, Reason));

               when 3      =>
                  return
                    (Ok => False, Failure => No_Convergence_Error (Reason));

               when others =>
                  return
                    (Ok      => False,
                     Failure =>
                       No_Value_Error
                         (Clip
                            ((if Status mod 256 = 8
                              then "unavailable: "
                              else "")
                             & Reason)));
            end case;
         end;
      end if;
      if not Plain_Ok then
         return (Ok => False, Failure => Plain_Fail);
      end if;
      Item.Count := Input'Length;
      for Index in 1 .. Input'Length loop
         Item.Gradient (Index) := Real (Long_Float (C_Grad (Index)));
      end loop;
      Item.Number := Plain_Item;
      Item.Spread := Real (Long_Float (C_Output.Std_Dev));
      if C_Output.Note /= 0 then
         declare
            Kind     : constant Interfaces.C.int := C_Output.Note mod 256;
            Position : constant Natural := Natural (C_Output.Note / 256);
         begin
            if Kind = 2 then
               Item.Note :=
                 (Kind   => Unavailable,
                  Input  => To_Text (""),
                  Reason => To_Text (Clip (Note_Text (C_Output.Note))));
               Item.Number := 0.0;
               Item.Spread := 0.0;
            else
               Item.Note :=
                 (Kind   => Near_Limit,
                  Input  =>
                    To_Text
                      (if Position in 1 .. Input'Length
                       then Name_At (Names, Position)
                       else ""),
                  Reason => To_Text (""));
            end if;
         end;
      end if;
      return (Ok => True, Item => Item);
   end Finish;

   function Beta (A, B : Measured) return Result is
      Plain : constant Bf.R.Result := Bf.Beta (A.Value, B.Value);
   begin
      return
        Finish
          (F_Beta,
           "a,b",
           [A, B],
           Plain.Ok,
           (if Plain.Ok then Plain.Value else 0.0),
           (if Plain.Ok then Nothing else Plain.Failure));
   end Beta;

   function Ln_Beta (A, B : Measured) return Result is
      Plain : constant Bf.R.Result := Bf.Ln_Beta (A.Value, B.Value);
   begin
      return
        Finish
          (F_Ln_Beta,
           "a,b",
           [A, B],
           Plain.Ok,
           (if Plain.Ok then Plain.Value else 0.0),
           (if Plain.Ok then Nothing else Plain.Failure));
   end Ln_Beta;

   function Beta_Inc_Inv (A, B, P : Measured) return Result is
      Plain : constant Bi.R.Result :=
        Bi.Beta_Inc_Inv (A.Value, B.Value, P.Value);
   begin
      return
        Finish
          (F_Beta_Inc_Inv,
           "a,b,p",
           [A, B, P],
           Plain.Ok,
           (if Plain.Ok then Plain.Value else 0.0),
           (if Plain.Ok then Nothing else Plain.Failure));
   end Beta_Inc_Inv;

   function Erf (X : Measured) return Result is
      Plain : constant Ex.E.R.Result := Ex.E.Erf (X.Value);
   begin
      return
        Finish
          (F_Erf,
           "x",
           [X],
           Plain.Ok,
           (if Plain.Ok then Plain.Value else 0.0),
           (if Plain.Ok then Nothing else Plain.Failure));
   end Erf;

   function Erfc (X : Measured) return Result is
      Plain : constant Ex.E.R.Result := Ex.E.Erfc (X.Value);
   begin
      return
        Finish
          (F_Erfc,
           "x",
           [X],
           Plain.Ok,
           (if Plain.Ok then Plain.Value else 0.0),
           (if Plain.Ok then Nothing else Plain.Failure));
   end Erfc;

   function Erfcx (X : Measured) return Result is
      Plain : constant Ex.R.Result := Ex.Erfcx (X.Value);
   begin
      return
        Finish
          (F_Erfcx,
           "x",
           [X],
           Plain.Ok,
           (if Plain.Ok then Plain.Value else 0.0),
           (if Plain.Ok then Nothing else Plain.Failure));
   end Erfcx;

   function Dawson (X : Measured) return Result is
      Plain : constant Ex.R.Result := Ex.Dawson (X.Value);
   begin
      return
        Finish
          (F_Dawson,
           "x",
           [X],
           Plain.Ok,
           (if Plain.Ok then Plain.Value else 0.0),
           (if Plain.Ok then Nothing else Plain.Failure));
   end Dawson;

   function Gamma (X : Measured) return Result is
      Plain : constant G.R.Result := G.Gamma (X.Value);
   begin
      return
        Finish
          (F_Gamma,
           "x",
           [X],
           Plain.Ok,
           (if Plain.Ok then Plain.Value else 0.0),
           (if Plain.Ok then Nothing else Plain.Failure));
   end Gamma;

   function Ln_Gamma (X : Measured) return Result is
      Plain : constant G.R.Result := G.Ln_Gamma (X.Value);
   begin
      return
        Finish
          (F_Ln_Gamma,
           "x",
           [X],
           Plain.Ok,
           (if Plain.Ok then Plain.Value else 0.0),
           (if Plain.Ok then Nothing else Plain.Failure));
   end Ln_Gamma;

   function Gamma_P_Inv (A, P : Measured) return Result is
      Plain : constant Gi.R.Result := Gi.Gamma_P_Inv (A.Value, P.Value);
   begin
      return
        Finish
          (F_Gamma_P_Inv,
           "a,p",
           [A, P],
           Plain.Ok,
           (if Plain.Ok then Plain.Value else 0.0),
           (if Plain.Ok then Nothing else Plain.Failure));
   end Gamma_P_Inv;

   function Gamma_Q_Inv (A, Q : Measured) return Result is
      Plain : constant Gi.R.Result := Gi.Gamma_Q_Inv (A.Value, Q.Value);
   begin
      return
        Finish
          (F_Gamma_Q_Inv,
           "a,q",
           [A, Q],
           Plain.Ok,
           (if Plain.Ok then Plain.Value else 0.0),
           (if Plain.Ok then Nothing else Plain.Failure));
   end Gamma_Q_Inv;

   function Gamma_Ratio (A, B : Measured) return Result is
      Plain : constant Gr.R.Result := Gr.Gamma_Ratio (A.Value, B.Value);
   begin
      return
        Finish
          (F_Gamma_Ratio,
           "a,b",
           [A, B],
           Plain.Ok,
           (if Plain.Ok then Plain.Value else 0.0),
           (if Plain.Ok then Nothing else Plain.Failure));
   end Gamma_Ratio;

   function Pochhammer (X, N : Measured) return Result is
      Plain : constant Gr.R.Result := Gr.Pochhammer (X.Value, N.Value);
   begin
      return
        Finish
          (F_Pochhammer,
           "x,n",
           [X, N],
           Plain.Ok,
           (if Plain.Ok then Plain.Value else 0.0),
           (if Plain.Ok then Nothing else Plain.Failure));
   end Pochhammer;

   function Beta_Inc (A, B, X : Measured) return Result is
      Plain : constant Ib.R.Result := Ib.Beta_Inc (A.Value, B.Value, X.Value);
   begin
      return
        Finish
          (F_Beta_Inc,
           "a,b,x",
           [A, B, X],
           Plain.Ok,
           (if Plain.Ok then Plain.Value else 0.0),
           (if Plain.Ok then Nothing else Plain.Failure));
   end Beta_Inc;

   function Gamma_P (A, X : Measured) return Result is
      Plain : constant Ig.R.Result := Ig.Gamma_P (A.Value, X.Value);
   begin
      return
        Finish
          (F_Gamma_P,
           "a,x",
           [A, X],
           Plain.Ok,
           (if Plain.Ok then Plain.Value else 0.0),
           (if Plain.Ok then Nothing else Plain.Failure));
   end Gamma_P;

   function Gamma_Q (A, X : Measured) return Result is
      Plain : constant Ig.R.Result := Ig.Gamma_Q (A.Value, X.Value);
   begin
      return
        Finish
          (F_Gamma_Q,
           "a,x",
           [A, X],
           Plain.Ok,
           (if Plain.Ok then Plain.Value else 0.0),
           (if Plain.Ok then Nothing else Plain.Failure));
   end Gamma_Q;

   function Digamma (X : Measured) return Result is
      Plain : constant Pg.R.Result := Pg.Digamma (X.Value);
   begin
      return
        Finish
          (F_Digamma,
           "x",
           [X],
           Plain.Ok,
           (if Plain.Ok then Plain.Value else 0.0),
           (if Plain.Ok then Nothing else Plain.Failure));
   end Digamma;

   function Trigamma (X : Measured) return Result is
      Plain : constant Pg.R.Result := Pg.Trigamma (X.Value);
   begin
      return
        Finish
          (F_Trigamma,
           "x",
           [X],
           Plain.Ok,
           (if Plain.Ok then Plain.Value else 0.0),
           (if Plain.Ok then Nothing else Plain.Failure));
   end Trigamma;

   function Erf_Inv (Q : Measured) return Result is
      Plain : constant Ei.R.Result := Ei.Erf_Inv (Q.Value);
   begin
      return
        Finish
          (F_Erf_Inv,
           "q",
           [Q],
           Plain.Ok,
           (if Plain.Ok then Plain.Value else 0.0),
           (if Plain.Ok then Nothing else Plain.Failure));
   end Erf_Inv;

   function Erfc_Inv (Q : Measured) return Result is
      Plain : constant Ei.R.Result := Ei.Erfc_Inv (Q.Value);
   begin
      return
        Finish
          (F_Erfc_Inv,
           "q",
           [Q],
           Plain.Ok,
           (if Plain.Ok then Plain.Value else 0.0),
           (if Plain.Ok then Nothing else Plain.Failure));
   end Erfc_Inv;

   function Normal_Quantile (P : Measured) return Result is
      Plain : constant Ei.R.Result := Ei.Normal_Quantile (P.Value);
   begin
      return
        Finish
          (F_Normal_Quantile,
           "p",
           [P],
           Plain.Ok,
           (if Plain.Ok then Plain.Value else 0.0),
           (if Plain.Ok then Nothing else Plain.Failure));
   end Normal_Quantile;

   function Normal_Quantile_Upper (Q : Measured) return Result is
      Plain : constant Ei.R.Result := Ei.Normal_Quantile_Upper (Q.Value);
   begin
      return
        Finish
          (F_Normal_Quantile_Upper,
           "q",
           [Q],
           Plain.Ok,
           (if Plain.Ok then Plain.Value else 0.0),
           (if Plain.Ok then Nothing else Plain.Failure));
   end Normal_Quantile_Upper;

   function Ln_Normal_Quantile (LN_P : Measured) return Result is
      Plain : constant Ei.R.Result := Ei.Ln_Normal_Quantile (LN_P.Value);
   begin
      return
        Finish
          (F_Ln_Normal_Quantile,
           "ln_p",
           [LN_P],
           Plain.Ok,
           (if Plain.Ok then Plain.Value else 0.0),
           (if Plain.Ok then Nothing else Plain.Failure));
   end Ln_Normal_Quantile;

   function Zeta (S : Measured) return Result is
      Plain : constant Pg.R.Result := Pg.Zeta (S.Value);
   begin
      return
        Finish
          (F_Zeta,
           "s",
           [S],
           Plain.Ok,
           (if Plain.Ok then Plain.Value else 0.0),
           (if Plain.Ok then Nothing else Plain.Failure));
   end Zeta;

   function Zetac (S : Measured) return Result is
      Plain : constant Pg.R.Result := Pg.Zetac (S.Value);
   begin
      return
        Finish
          (F_Zetac,
           "s",
           [S],
           Plain.Ok,
           (if Plain.Ok then Plain.Value else 0.0),
           (if Plain.Ok then Nothing else Plain.Failure));
   end Zetac;

   function Dilog (X : Measured) return Result is
      Plain : constant Pg.R.Result := Pg.Dilog (X.Value);
   begin
      return
        Finish
          (F_Dilog,
           "x",
           [X],
           Plain.Ok,
           (if Plain.Ok then Plain.Value else 0.0),
           (if Plain.Ok then Nothing else Plain.Failure));
   end Dilog;

   function Dirichlet_Eta (S : Measured) return Result is
      Plain : constant Pg.R.Result := Pg.Dirichlet_Eta (S.Value);
   begin
      return
        Finish
          (F_Dirichlet_Eta,
           "s",
           [S],
           Plain.Ok,
           (if Plain.Ok then Plain.Value else 0.0),
           (if Plain.Ok then Nothing else Plain.Failure));
   end Dirichlet_Eta;

   function Struve_H0 (X : Measured) return Result is
      Plain : constant Sv.R.Result := Sv.Struve_H0 (X.Value);
   begin
      return
        Finish
          (F_Struve_H0,
           "x",
           [X],
           Plain.Ok,
           (if Plain.Ok then Plain.Value else 0.0),
           (if Plain.Ok then Nothing else Plain.Failure));
   end Struve_H0;

   function Struve_H1 (X : Measured) return Result is
      Plain : constant Sv.R.Result := Sv.Struve_H1 (X.Value);
   begin
      return
        Finish
          (F_Struve_H1,
           "x",
           [X],
           Plain.Ok,
           (if Plain.Ok then Plain.Value else 0.0),
           (if Plain.Ok then Nothing else Plain.Failure));
   end Struve_H1;

   function Struve_L0 (X : Measured) return Result is
      Plain : constant Sv.R.Result := Sv.Struve_L0 (X.Value);
   begin
      return
        Finish
          (F_Struve_L0,
           "x",
           [X],
           Plain.Ok,
           (if Plain.Ok then Plain.Value else 0.0),
           (if Plain.Ok then Nothing else Plain.Failure));
   end Struve_L0;

   function Struve_L1 (X : Measured) return Result is
      Plain : constant Sv.R.Result := Sv.Struve_L1 (X.Value);
   begin
      return
        Finish
          (F_Struve_L1,
           "x",
           [X],
           Plain.Ok,
           (if Plain.Ok then Plain.Value else 0.0),
           (if Plain.Ok then Nothing else Plain.Failure));
   end Struve_L1;

   function Hurwitz_Zeta (S, Q : Measured) return Result is
      Plain : constant Pg.R.Result := Pg.Hurwitz_Zeta (S.Value, Q.Value);
   begin
      return
        Finish
          (F_Hurwitz_Zeta,
           "s,q",
           [S, Q],
           Plain.Ok,
           (if Plain.Ok then Plain.Value else 0.0),
           (if Plain.Ok then Nothing else Plain.Failure));
   end Hurwitz_Zeta;

   function Erfi (X : Measured) return Result is
      Plain : constant Ex.R.Result := Ex.Erfi (X.Value);
   begin
      return
        Finish
          (F_Erfi,
           "x",
           [X],
           Plain.Ok,
           (if Plain.Ok then Plain.Value else 0.0),
           (if Plain.Ok then Nothing else Plain.Failure));
   end Erfi;

   function Ln_Erfc (X : Measured) return Result is
      Plain : constant Ex.R.Result := Ex.Ln_Erfc (X.Value);
   begin
      return
        Finish
          (F_Ln_Erfc,
           "x",
           [X],
           Plain.Ok,
           (if Plain.Ok then Plain.Value else 0.0),
           (if Plain.Ok then Nothing else Plain.Failure));
   end Ln_Erfc;

   function Normal_Cdf (X : Measured) return Result is
      Plain : constant Ex.R.Result := Ex.Normal_Cdf (X.Value);
   begin
      return
        Finish
          (F_Normal_Cdf,
           "x",
           [X],
           Plain.Ok,
           (if Plain.Ok then Plain.Value else 0.0),
           (if Plain.Ok then Nothing else Plain.Failure));
   end Normal_Cdf;

   function Ln_Normal_Cdf (X : Measured) return Result is
      Plain : constant Ex.R.Result := Ex.Ln_Normal_Cdf (X.Value);
   begin
      return
        Finish
          (F_Ln_Normal_Cdf,
           "x",
           [X],
           Plain.Ok,
           (if Plain.Ok then Plain.Value else 0.0),
           (if Plain.Ok then Nothing else Plain.Failure));
   end Ln_Normal_Cdf;

   function Ln_Pochhammer (X, N : Measured) return Result is
      Plain : constant Gr.R.Result := Gr.Ln_Pochhammer (X.Value, N.Value);
   begin
      return
        Finish
          (F_Ln_Pochhammer,
           "x,n",
           [X, N],
           Plain.Ok,
           (if Plain.Ok then Plain.Value else 0.0),
           (if Plain.Ok then Nothing else Plain.Failure));
   end Ln_Pochhammer;

   function Binomial (N, K : Measured) return Result is
      Plain : constant Gr.R.Result := Gr.Binomial (N.Value, K.Value);
   begin
      return
        Finish
          (F_Binomial,
           "n,k",
           [N, K],
           Plain.Ok,
           (if Plain.Ok then Plain.Value else 0.0),
           (if Plain.Ok then Nothing else Plain.Failure));
   end Binomial;

   function Ln_Binomial (N, K : Measured) return Result is
      Plain : constant Gr.R.Result := Gr.Ln_Binomial (N.Value, K.Value);
   begin
      return
        Finish
          (F_Ln_Binomial,
           "n,k",
           [N, K],
           Plain.Ok,
           (if Plain.Ok then Plain.Value else 0.0),
           (if Plain.Ok then Nothing else Plain.Failure));
   end Ln_Binomial;

   function Beta_Inc_C (A, B, X : Measured) return Result is
      Plain : constant Ib.R.Result :=
        Ib.Beta_Inc_C (A.Value, B.Value, X.Value);
   begin
      return
        Finish
          (F_Beta_Inc_C,
           "a,b,x",
           [A, B, X],
           Plain.Ok,
           (if Plain.Ok then Plain.Value else 0.0),
           (if Plain.Ok then Nothing else Plain.Failure));
   end Beta_Inc_C;

   function Student_T_Cdf (Df, T : Measured) return Result is
      Plain : constant Ib.R.Result := Ib.Student_T_Cdf (Df.Value, T.Value);
   begin
      return
        Finish
          (F_Student_T_Cdf,
           "df,t",
           [Df, T],
           Plain.Ok,
           (if Plain.Ok then Plain.Value else 0.0),
           (if Plain.Ok then Nothing else Plain.Failure));
   end Student_T_Cdf;

   function F_Cdf (D1, D2, X : Measured) return Result is
      Plain : constant Ib.R.Result := Ib.F_Cdf (D1.Value, D2.Value, X.Value);
   begin
      return
        Finish
          (F_F_Cdf,
           "d1,d2,x",
           [D1, D2, X],
           Plain.Ok,
           (if Plain.Ok then Plain.Value else 0.0),
           (if Plain.Ok then Nothing else Plain.Failure));
   end F_Cdf;

   function F_Sf (D1, D2, X : Measured) return Result is
      Plain : constant Ib.R.Result := Ib.F_Sf (D1.Value, D2.Value, X.Value);
   begin
      return
        Finish
          (F_F_Sf,
           "d1,d2,x",
           [D1, D2, X],
           Plain.Ok,
           (if Plain.Ok then Plain.Value else 0.0),
           (if Plain.Ok then Nothing else Plain.Failure));
   end F_Sf;

   function Expint_E1 (X : Measured) return Result is
      Plain : constant Ig.R.Result := Ig.Expint_E1 (X.Value);
   begin
      return
        Finish
          (F_Expint_E1,
           "x",
           [X],
           Plain.Ok,
           (if Plain.Ok then Plain.Value else 0.0),
           (if Plain.Ok then Nothing else Plain.Failure));
   end Expint_E1;

   function Expint_En (N : Natural; X : Measured) return Result is
      Plain : constant Ig.R.Result := Ig.Expint_En (N, X.Value);
   begin
      return
        Finish
          (F_Expint_En,
           "x",
           [X],
           Plain.Ok,
           (if Plain.Ok then Plain.Value else 0.0),
           (if Plain.Ok then Nothing else Plain.Failure),
           Extra_1 => Interfaces.C.double (N));
   end Expint_En;

   function Polygamma (N : Natural; X : Measured) return Result is
      Plain : constant Pg.R.Result := Pg.Polygamma (N, X.Value);
   begin
      return
        Finish
          (F_Polygamma,
           "x",
           [X],
           Plain.Ok,
           (if Plain.Ok then Plain.Value else 0.0),
           (if Plain.Ok then Nothing else Plain.Failure),
           Extra_1 => Interfaces.C.double (N));
   end Polygamma;

   function Binomial_Cdf (K, N : Real; P : Measured) return Result is
      Plain : constant Ib.R.Result := Ib.Binomial_Cdf (K, N, P.Value);
   begin
      return
        Finish
          (F_Binomial_Cdf,
           "p",
           [P],
           Plain.Ok,
           (if Plain.Ok then Plain.Value else 0.0),
           (if Plain.Ok then Nothing else Plain.Failure),
           Extra_1 => Interfaces.C.double (K),
           Extra_2 => Interfaces.C.double (N));
   end Binomial_Cdf;

<<<<<<< HEAD
   function Sin_Integral (X : Measured) return Result is
      Plain : constant Ft.R.Result := Ft.Sin_Integral (X.Value);
   begin
      return
        Finish
          (F_Sin_Integral,
           "x",
           [X],
           Plain.Ok,
           (if Plain.Ok then Plain.Value else 0.0),
           (if Plain.Ok then Nothing else Plain.Failure));
   end Sin_Integral;

   function Cos_Integral (X : Measured) return Result is
      Plain : constant Ft.R.Result := Ft.Cos_Integral (X.Value);
   begin
      return
        Finish
          (F_Cos_Integral,
           "x",
           [X],
           Plain.Ok,
           (if Plain.Ok then Plain.Value else 0.0),
           (if Plain.Ok then Nothing else Plain.Failure));
   end Cos_Integral;

   function Sinh_Integral (X : Measured) return Result is
      Plain : constant Ft.R.Result := Ft.Sinh_Integral (X.Value);
   begin
      return
        Finish
          (F_Sinh_Integral,
           "x",
           [X],
           Plain.Ok,
           (if Plain.Ok then Plain.Value else 0.0),
           (if Plain.Ok then Nothing else Plain.Failure));
   end Sinh_Integral;

   function Cosh_Integral (X : Measured) return Result is
      Plain : constant Ft.R.Result := Ft.Cosh_Integral (X.Value);
   begin
      return
        Finish
          (F_Cosh_Integral,
           "x",
           [X],
           Plain.Ok,
           (if Plain.Ok then Plain.Value else 0.0),
           (if Plain.Ok then Nothing else Plain.Failure));
   end Cosh_Integral;

   function Fresnel_C (X : Measured) return Result is
      Plain : constant Ft.R.Result := Ft.Fresnel_C (X.Value);
   begin
      return
        Finish
          (F_Fresnel_C,
           "x",
           [X],
           Plain.Ok,
           (if Plain.Ok then Plain.Value else 0.0),
           (if Plain.Ok then Nothing else Plain.Failure));
   end Fresnel_C;

   function Fresnel_S (X : Measured) return Result is
      Plain : constant Ft.R.Result := Ft.Fresnel_S (X.Value);
   begin
      return
        Finish
          (F_Fresnel_S,
           "x",
           [X],
           Plain.Ok,
           (if Plain.Ok then Plain.Value else 0.0),
           (if Plain.Ok then Nothing else Plain.Failure));
   end Fresnel_S;

   function Expint_Ei (X : Measured) return Result is
      Plain : constant Xe.R.Result := Xe.Expint_Ei (X.Value);
   begin
      return
        Finish
          (F_Expint_Ei,
           "x",
           [X],
           Plain.Ok,
           (if Plain.Ok then Plain.Value else 0.0),
           (if Plain.Ok then Nothing else Plain.Failure));
   end Expint_Ei;

   function Expint_Ei_Scaled (X : Measured) return Result is
      Plain : constant Xe.R.Result := Xe.Expint_Ei_Scaled (X.Value);
   begin
      return
        Finish
          (F_Expint_Ei_Scaled,
           "x",
           [X],
           Plain.Ok,
           (if Plain.Ok then Plain.Value else 0.0),
           (if Plain.Ok then Nothing else Plain.Failure));
   end Expint_Ei_Scaled;

   function Expint_Ein (X : Measured) return Result is
      Plain : constant Xe.R.Result := Xe.Expint_Ein (X.Value);
   begin
      return
        Finish
          (F_Expint_Ein,
           "x",
           [X],
           Plain.Ok,
           (if Plain.Ok then Plain.Value else 0.0),
           (if Plain.Ok then Nothing else Plain.Failure));
   end Expint_Ein;

   function Log_Integral (X : Measured) return Result is
      Plain : constant Xe.R.Result := Xe.Log_Integral (X.Value);
   begin
      return
        Finish
          (F_Log_Integral,
           "x",
           [X],
           Plain.Ok,
           (if Plain.Ok then Plain.Value else 0.0),
           (if Plain.Ok then Nothing else Plain.Failure));
   end Log_Integral;

   function Log_Integral_Offset (X : Measured) return Result is
      Plain : constant Xe.R.Result := Xe.Log_Integral_Offset (X.Value);
   begin
      return
        Finish
          (F_Log_Integral_Offset,
           "x",
           [X],
           Plain.Ok,
           (if Plain.Ok then Plain.Value else 0.0),
           (if Plain.Ok then Nothing else Plain.Failure));
   end Log_Integral_Offset;

   function Logit (P : Measured) return Result is
      Plain : constant Sb.R.Result := Sb.Logit (P.Value);
   begin
      return
        Finish
          (F_Logit,
           "p",
           [P],
           Plain.Ok,
           (if Plain.Ok then Plain.Value else 0.0),
           (if Plain.Ok then Nothing else Plain.Failure));
   end Logit;

   function Expit (X : Measured) return Result is
      Plain : constant Real := Sb.Expit (X.Value);
   begin
      return Finish (F_Expit, "x", [X], True, Plain, Nothing);
   end Expit;

   function Exprel (X : Measured) return Result is
      Plain : constant Real := Sb.Exprel (X.Value);
   begin
      return Finish (F_Exprel, "x", [X], True, Plain, Nothing);
   end Exprel;

   function Log1pexp (X : Measured) return Result is
      Plain : constant Real := Sb.Log1p_Exp (X.Value);
   begin
      return Finish (F_Log1pexp, "x", [X], True, Plain, Nothing);
   end Log1pexp;

   function Sinc (X : Measured) return Result is
      Plain : constant Real := Sb.Sinc (X.Value);
   begin
      return Finish (F_Sinc, "x", [X], True, Plain, Nothing);
   end Sinc;

   function Xlogy (X, Y : Measured) return Result is
      Plain : constant Real := Sb.Xlogy (X.Value, Y.Value);
   begin
      return Finish (F_Xlogy, "x,y", [X, Y], True, Plain, Nothing);
   end Xlogy;
=======
   function Bessel_Result (Id : Bessel_Id; Nu, X : Measured) return Result;

   function Bessel_Result (Id : Bessel_Id; Nu, X : Measured) return Result is
      C_Nu     : constant C_Measured :=
        (Interfaces.C.double (Nu.Value), Interfaces.C.double (Nu.Std_Dev));
      C_X      : constant C_Measured :=
        (Interfaces.C.double (X.Value), Interfaces.C.double (X.Std_Dev));
      C_Output : C_Out;
      Detail   : C_Detail;
      Status   : Interfaces.C.int;
      Item     : Measured_Result;
   begin
      Status := Call_Bessel (Id, C_Nu, C_X, C_Output, Detail);
      if Status /= 0 then
         declare
            Field  : constant String :=
              Clip (Interfaces.C.To_Ada (Detail.Field));
            Reason : constant String :=
              Clip (Interfaces.C.To_Ada (Detail.Reason));
         begin
            case Status mod 256 is
               when 1      =>
                  return
                    (Ok      => False,
                     Failure => Invalid_Input_Error (Field, Reason));

               when 3      =>
                  return
                    (Ok => False, Failure => No_Convergence_Error (Reason));

               when others =>
                  return
                    (Ok      => False,
                     Failure =>
                       No_Value_Error
                         (Clip
                            ((if Status mod 256 = 8
                              then "unavailable: "
                              else "")
                             & Reason)));
            end case;
         end;
      end if;
      Item.Number := Real (C_Output.Value);
      Item.Spread := Real (C_Output.Std_Dev);
      if C_Output.Note /= 0 then
         Item.Note :=
           (Kind   => Near_Limit,
            Input  => To_Text (if C_Output.Note / 256 = 1 then "nu" else "x"),
            Reason => To_Text (""));
      end if;
      return (Ok => True, Item => Item);
   end Bessel_Result;

   function Bessel_J_Nu (Nu, X : Measured) return Result
   is (Bessel_Result (F_Bessel_J_Nu, Nu, X));

   function Bessel_Y_Nu (Nu, X : Measured) return Result
   is (Bessel_Result (F_Bessel_Y_Nu, Nu, X));

   function Bessel_I_Nu (Nu, X : Measured) return Result
   is (Bessel_Result (F_Bessel_I_Nu, Nu, X));

   function Bessel_K_Nu (Nu, X : Measured) return Result
   is (Bessel_Result (F_Bessel_K_Nu, Nu, X));

   function Bessel_I_Nu_Scaled (Nu, X : Measured) return Result
   is (Bessel_Result (F_Bessel_I_Nu_Scaled, Nu, X));

   function Bessel_K_Nu_Scaled (Nu, X : Measured) return Result
   is (Bessel_Result (F_Bessel_K_Nu_Scaled, Nu, X));
>>>>>>> 63b2ba3e3133c8a6215fe4d6cf31f9f83326955f

end Ricemath_Special.Uncertain;

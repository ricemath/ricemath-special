with Interfaces.C;
with Ricemath_Special.Erf;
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
      Plain_Fail : Error) return Result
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
      Status := Call (Id, C_In, C_Output, C_Grad, Detail);
      if Status /= 0 then
         declare
            Field  : constant String :=
              Clip (Interfaces.C.To_Ada (Detail.Field));
            Reason : constant String :=
              Clip (Interfaces.C.To_Ada (Detail.Reason));
         begin
            case Status is
               when 1      =>
                  return
                    (Ok      => False,
                     Failure => Invalid_Input_Error (Field, Reason));

               when 3      =>
                  return
                    (Ok => False, Failure => No_Convergence_Error (Reason));

               when others =>
                  return (Ok => False, Failure => No_Value_Error (Reason));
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
   begin
      return Finish (F_Beta, "a,b", [A, B], Bf.Beta (A.Value, B.Value));
   end Beta;

   function Ln_Beta (A, B : Measured) return Result is
   begin
      return Finish (F_Ln_Beta, "a,b", [A, B], Bf.Ln_Beta (A.Value, B.Value));
   end Ln_Beta;

   function Beta_Inc_Inv (A, B, P : Measured) return Result is
   begin
      return
        Finish
          (F_Beta_Inc_Inv,
           "a,b,p",
           [A, B, P],
           Bi.Beta_Inc_Inv (A.Value, B.Value, P.Value));
   end Beta_Inc_Inv;

   function Erf (X : Measured) return Result is
   begin
      return Finish (F_Erf, "x", [X], Ex.E.Erf (X.Value));
   end Erf;

   function Erfc (X : Measured) return Result is
   begin
      return Finish (F_Erfc, "x", [X], Ex.E.Erfc (X.Value));
   end Erfc;

   function Erfcx (X : Measured) return Result is
   begin
      return Finish (F_Erfcx, "x", [X], Ex.Erfcx (X.Value));
   end Erfcx;

   function Dawson (X : Measured) return Result is
   begin
      return Finish (F_Dawson, "x", [X], Ex.Dawson (X.Value));
   end Dawson;

   function Gamma (X : Measured) return Result is
   begin
      return Finish (F_Gamma, "x", [X], G.Gamma (X.Value));
   end Gamma;

   function Ln_Gamma (X : Measured) return Result is
   begin
      return Finish (F_Ln_Gamma, "x", [X], G.Ln_Gamma (X.Value));
   end Ln_Gamma;

   function Gamma_P_Inv (A, P : Measured) return Result is
   begin
      return
        Finish
          (F_Gamma_P_Inv, "a,p", [A, P], Gi.Gamma_P_Inv (A.Value, P.Value));
   end Gamma_P_Inv;

   function Gamma_Q_Inv (A, Q : Measured) return Result is
   begin
      return
        Finish
          (F_Gamma_Q_Inv, "a,q", [A, Q], Gi.Gamma_Q_Inv (A.Value, Q.Value));
   end Gamma_Q_Inv;

   function Gamma_Ratio (A, B : Measured) return Result is
   begin
      return
        Finish
          (F_Gamma_Ratio, "a,b", [A, B], Gr.Gamma_Ratio (A.Value, B.Value));
   end Gamma_Ratio;

   function Pochhammer (X, N : Measured) return Result is
   begin
      return
        Finish (F_Pochhammer, "x,n", [X, N], Gr.Pochhammer (X.Value, N.Value));
   end Pochhammer;

   function Beta_Inc (A, B, X : Measured) return Result is
   begin
      return
        Finish
          (F_Beta_Inc,
           "a,b,x",
           [A, B, X],
           Ib.Beta_Inc (A.Value, B.Value, X.Value));
   end Beta_Inc;

   function Gamma_P (A, X : Measured) return Result is
   begin
      return Finish (F_Gamma_P, "a,x", [A, X], Ig.Gamma_P (A.Value, X.Value));
   end Gamma_P;

   function Gamma_Q (A, X : Measured) return Result is
   begin
      return Finish (F_Gamma_Q, "a,x", [A, X], Ig.Gamma_Q (A.Value, X.Value));
   end Gamma_Q;

   function Digamma (X : Measured) return Result is
   begin
      return Finish (F_Digamma, "x", [X], Pg.Digamma (X.Value));
   end Digamma;

   function Trigamma (X : Measured) return Result is
   begin
      return Finish (F_Trigamma, "x", [X], Pg.Trigamma (X.Value));
   end Trigamma;

end Ricemath_Special.Uncertain;

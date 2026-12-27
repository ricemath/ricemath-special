with Ricemath_Special.Bessel;
with Ricemath_Special.Bessel_Zeros_Table;

package body Ricemath_Special.Bessel_Zeros
  with SPARK_Mode => Off
is
   --  Float arithmetic is done in Long_Float, as the Rust module does.

   package Whole is new Ricemath_Special.Bessel (Long_Float);
   package T renames Ricemath_Special.Bessel_Zeros_Table;

   N_Max : constant := 100;
   K_Max : constant := 1000;

   type Kind is (Zero_J, Zero_Y, Zero_JP);

   --  An internal result: a value or an error.
   type Value (Ok : Boolean := False) is record
      case Ok is
         when True  => V, D : Long_Float := 0.0;
         when False => Err : Error;
      end case;
   end record;

   function Ok (V, D : Long_Float) return Value
   is ((Ok => True, V => V, D => D));

   function Not_Supported (Name : String) return Error
   is (Invalid_Input_Error
         (Name, "not supported: outside n <= 100, 1 <= k <= 1000"));

   --  The function and its slope (for Zero_JP: J' and J'') at x.
   function Eval (Which : Kind; N : Natural; X : Long_Float) return Value;

   function Eval (Which : Kind; N : Natural; X : Long_Float) return Value is
      Top : constant Natural := Natural'Max (N, 1);
      Vs  : Whole.Real_Array (0 .. Top);
      St  : Whole.R.Result;
   begin
      if Which = Zero_Y then
         Whole.Bessel_Y_Fill (X, Vs, St);
      else
         Whole.Bessel_J_Fill (X, Vs, St);
      end if;
      if not St.Ok then
         return (Ok => False, Err => St.Failure);
      end if;
      declare
         F : constant Long_Float := Vs (N);
         D : constant Long_Float :=
           (if N = 0 then -Vs (1) else Vs (N - 1) - Long_Float (N) / X * F);
         NX : constant Long_Float := Long_Float (N) / X;
      begin
         if Which = Zero_JP then
            return Ok (D, -D / X - (1.0 - NX * NX) * F);
         end if;
         return Ok (F, D);
      end;
   end Eval;

   function Refine
     (Which : Kind; N : Natural; A0, B0 : Long_Float; Pos : Boolean)
      return Value;

   function Refine
     (Which : Kind; N : Natural; A0, B0 : Long_Float; Pos : Boolean)
      return Value
   is
      A : Long_Float := A0;
      B : Long_Float := B0;
      X : Long_Float := A + (B - A) / 2.0;
   begin
      for Unused in 1 .. 200 loop
         declare
            E    : constant Value := Eval (Which, N, X);
            Next : Long_Float;
         begin
            if not E.Ok then
               return E;
            elsif E.V = 0.0 then
               return Ok (X, 0.0);
            end if;
            if (E.V > 0.0) = Pos then
               A := X;
            else
               B := X;
            end if;
            Next := X - E.V / E.D;
            if not (Next > A and then Next < B) then
               Next := A + (B - A) / 2.0;
            end if;
            if abs (Next - X) <= 1.1e-16 * X or else (B - A) <= 2.2e-16 * B
            then
               return Ok (Next, 0.0);
            end if;
            X := Next;
         end;
      end loop;
      return (Ok => False,
              Err => No_Convergence_Error
                       ("the zero refinement did not converge"));
   end Refine;

   function Next_Zero
     (Which : Kind; N : Natural; Z : Long_Float) return Value;

   function Next_Zero
     (Which : Kind; N : Natural; Z : Long_Float) return Value
   is
      A  : Long_Float := Z + 2.0;
      Fa : constant Value := Eval (Which, N, A);
   begin
      if not Fa.Ok then
         return Fa;
      end if;
      declare
         Pos : constant Boolean := Fa.V > 0.0;
      begin
         for Unused in 1 .. 400 loop
            declare
               B  : constant Long_Float := A + 0.5;
               Fb : constant Value := Eval (Which, N, B);
            begin
               if not Fb.Ok then
                  return Fb;
               elsif (Fb.V > 0.0) /= Pos then
                  return Refine (Which, N, A, B, Pos);
               end if;
               A := B;
            end;
         end loop;
      end;
      return (Ok => False,
              Err => No_Convergence_Error ("no sign change found"));
   end Next_Zero;

   function First (Which : Kind; N : Natural) return Long_Float
   is (case Which is
          when Zero_J  => T.First_J (N),
          when Zero_Y  => T.First_Y (N),
          when Zero_JP => T.First_JP (N));

   function Zero (Which : Kind; N, K : Natural) return R.Result;

   function Zero (Which : Kind; N, K : Natural) return R.Result is
      Z : Long_Float;
   begin
      if N > N_Max then
         return R.Fail (Not_Supported ("n"));
      elsif K = 0 or else K > K_Max then
         return R.Fail (Not_Supported ("k"));
      end if;
      Z := First (Which, N);
      for Unused in 2 .. K loop
         declare
            Nz : constant Value := Next_Zero (Which, N, Z);
         begin
            if not Nz.Ok then
               return R.Fail (Nz.Err);
            end if;
            Z := Nz.V;
         end;
      end loop;
      return R.Success (Real (Z));
   end Zero;

   function Bessel_J_Zero (N, K : Natural) return R.Result
   is (Zero (Zero_J, N, K));

   function Bessel_Y_Zero (N, K : Natural) return R.Result
   is (Zero (Zero_Y, N, K));

   function Bessel_J_Prime_Zero (N, K : Natural) return R.Result
   is (Zero (Zero_JP, N, K));

   procedure Bessel_J_Zeros
     (N : Natural; Values : out Real_Array; Status : out R.Result)
   is
      Z : Long_Float := 0.0;
   begin
      Values := [others => 0.0];
      Status := R.Success (0.0);
      if N > N_Max then
         Status := R.Fail (Not_Supported ("n"));
         return;
      elsif Values'Length > K_Max then
         Status := R.Fail (Not_Supported ("out"));
         return;
      end if;
      for I in Values'Range loop
         if I = Values'First then
            Z := First (Zero_J, N);
         else
            declare
               Nz : constant Value := Next_Zero (Zero_J, N, Z);
            begin
               if not Nz.Ok then
                  Status := R.Fail (Nz.Err);
                  return;
               end if;
               Z := Nz.V;
            end;
         end if;
         Values (I) := Real (Z);
      end loop;
   end Bessel_J_Zeros;

end Ricemath_Special.Bessel_Zeros;

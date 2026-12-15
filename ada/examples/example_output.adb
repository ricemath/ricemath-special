with Ada.Long_Float_Text_IO;
with Ricemath_Special;
with Ricemath_Special.Erf;
with Ricemath_Special.Gamma;

package body Example_Output is

   LF : constant Character := Character'Val (10);

   function Image (Item : Long_Float) return String is
      Buffer : String (1 .. 24);
   begin
      Ada.Long_Float_Text_IO.Put (Buffer, Item, Aft => 9, Exp => 0);
      for First in Buffer'Range loop
         if Buffer (First) /= ' ' then
            return Buffer (First .. Buffer'Last);
         end if;
      end loop;
      return Buffer;
   end Image;

   function Text return String is
      --  begin example
      package G is new Ricemath_Special.Gamma (Long_Float);
      package E is new Ricemath_Special.Erf (Long_Float);

      Erf_Half   : constant E.R.Result := E.Erf (0.5);
      Gamma_Half : constant G.R.Result := G.Gamma (5.5);
      Too_Big    : constant G.R.Result := G.Gamma (171.625);
      Output     : String (1 .. 400);
      Last       : Natural := 0;

      procedure Line (Item : String) is
      begin
         Output (Last + 1 .. Last + Item'Length + 1) := Item & LF;
         Last := Last + Item'Length + 1;
      end Line;
   begin
      if Erf_Half.Ok then
         Line ("erf(0.5) = " & Image (Erf_Half.Value));
      end if;
      if Gamma_Half.Ok then
         Line ("gamma(5.5) = " & Image (Gamma_Half.Value));
      end if;
      if not Too_Big.Ok then
         Line ("gamma(171.625): " & Ricemath_Special.Display (Too_Big.Failure));
      end if;
      --  end example
      return Output (1 .. Last);
   end Text;

end Example_Output;

--  Special functions of the ricemath_special crate, Ada port.
--  Errors are values, not exceptions. Same texts as the Rust Error type.

package Ricemath_Special
  with SPARK_Mode => On
is

   Version : constant String := "0.1.1";
   --  The crate version. It equals the version in Cargo.toml.

   Max_Text : constant := 96;
   --  The most characters in a name or a reason.

   subtype Text_Length is Natural range 0 .. Max_Text;

   type Text is record
      Length : Text_Length := 0;
      Data   : String (1 .. Max_Text) := [others => ' '];
   end record;
   --  A short text of fixed capacity. No heap is used.

   function To_Text (Item : String) return Text
     with Pre => Item'Length <= Max_Text;

   function To_String (Item : Text) return String
     with Post => To_String'Result'Length = Item.Length;

   type Error_Kind is (Invalid_Input, No_Value, No_Convergence);
   --  One kind for each variant of the Rust Error enum.

   type Error (Kind : Error_Kind := No_Value) is record
      Reason : Text;
      case Kind is
         when Invalid_Input =>
            Name : Text;
         when No_Value | No_Convergence =>
            null;
      end case;
   end record;

   function Invalid_Input_Error (Name, Reason : String) return Error
     with Pre => Name'Length <= Max_Text and then Reason'Length <= Max_Text;

   function No_Value_Error (Reason : String) return Error
     with Pre => Reason'Length <= Max_Text;

   function No_Convergence_Error (Reason : String) return Error
     with Pre => Reason'Length <= Max_Text;

   Max_Display : constant := 2 * Max_Text + 32;

   function Display (Item : Error) return String
     with Post => Display'Result'Length <= Max_Display;
   --  The text of the Rust Display of the same error.

   generic
      type Real is digits <>;
   package Results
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
      --  The result of a function: a value or an error.

      function Success (Item : Real) return Result
      is ((Ok => True, Value => Item));

      function Fail (Item : Error) return Result
      is ((Ok => False, Failure => Item));

   end Results;

   package Float_Results is new Results (Float);

   package Long_Float_Results is new Results (Long_Float);

end Ricemath_Special;

package body Ricemath_Special
  with SPARK_Mode => On
is

   function To_Text (Item : String) return Text is
      Result : Text;
   begin
      Result.Length := Item'Length;
      Result.Data (1 .. Item'Length) := Item;
      return Result;
   end To_Text;

   function To_String (Item : Text) return String is
   begin
      return Item.Data (1 .. Item.Length);
   end To_String;

   function Invalid_Input_Error (Name, Reason : String) return Error is
   begin
      return
        (Kind   => Invalid_Input,
         Reason => To_Text (Reason),
         Name   => To_Text (Name));
   end Invalid_Input_Error;

   function No_Value_Error (Reason : String) return Error is
   begin
      return (Kind => No_Value, Reason => To_Text (Reason));
   end No_Value_Error;

   function No_Convergence_Error (Reason : String) return Error is
   begin
      return (Kind => No_Convergence, Reason => To_Text (Reason));
   end No_Convergence_Error;

   function Display (Item : Error) return String is
   begin
      case Item.Kind is
         when Invalid_Input  =>
            return
              "invalid input "
              & To_String (Item.Name)
              & ": "
              & To_String (Item.Reason);

         when No_Value       =>
            return "no value: " & To_String (Item.Reason);

         when No_Convergence =>
            return "no convergence: " & To_String (Item.Reason);
      end case;
   end Display;

end Ricemath_Special;

package body Ricemath_Special.Bulk
  with SPARK_Mode => Off
is
   use type C_Int;
   type Addresses is array (Positive range <>) of System.Address
   with Convention => C;
   function C_Name
     (Id : C_Int; Buffer : out Interfaces.C.char_array; Capacity : Size)
      return C_Int
   with Import, Convention => C, External_Name => "rm_special_function_name";
   function C_Init (Item : out Summary; N : Size) return C_Int
   with
     Import,
     Convention    => C,
     External_Name => "rm_special_summary" & "_init";
   function Initialize_Summary (Item : out Summary) return C_Int is
   begin
      return C_Init (Item, 1);
   end Initialize_Summary;
   procedure Function_Name (Id : C_Int; Name : out Text; Status : out C_Int) is
      Buffer : Interfaces.C.char_array (0 .. Max_Text) :=
        [others => Interfaces.C.nul];
   begin
      Status := C_Name (Id, Buffer, Buffer'Length);
      Name :=
        To_Text (if Status = 0 then Interfaces.C.To_Ada (Buffer) else "");
   end Function_Name;
   function C_Batch
     (Id             : C_Int;
      Rows, N_Inputs : Size;
      Input          : Addresses;
      N_Outputs      : Size;
      Output         : Addresses;
      Row_Status     : System.Address) return C_Int
   with Import, Convention => C, External_Name => "rm_special_call_batch";
   function C_Stats
     (Id                 : C_Int;
      Rows               : Size;
      First_Row          : U64;
      N_Inputs           : Size;
      Input              : Addresses;
      Output, Row_Status : System.Address;
      Stats              : in out Bulk_Stats) return C_Int
   with
     Import,
     Convention    => C,
     External_Name => "rm_special_call_batch_stats";
   function Shape
     (Input : Columns; Rows, Status_Length : Natural) return Boolean;
   function Shape
     (Input : Columns; Rows, Status_Length : Natural) return Boolean is
   begin
      if Status_Length /= Rows then
         return False;
      end if;
      for C of Input loop
         if C = null or else C'Length /= Rows then
            return False;
         end if;
      end loop;
      return True;
   end Shape;
   function Call_Batch
     (Id         : C_Int;
      Input      : Columns;
      Output     : out Values;
      Row_Status : out Statuses) return C_Int
   is
      P : Addresses (Input'Range);
      O : constant Addresses := [1 => Output'Address];
   begin
      if not Shape (Input, Output'Length, Row_Status'Length) then
         return 1;
      end if;
      for I in Input'Range loop
         P (I) := Input (I).all'Address;
      end loop;
      return
        C_Batch (Id, Output'Length, Input'Length, P, 1, O, Row_Status'Address);
   end Call_Batch;
   function Call_Batch_Stats
     (Id         : C_Int;
      First_Row  : U64;
      Input      : Columns;
      Output     : out Values;
      Row_Status : out Statuses;
      Stats      : in out Bulk_Stats) return C_Int
   is
      P : Addresses (Input'Range);
   begin
      if not Shape (Input, Output'Length, Row_Status'Length) then
         return 1;
      end if;
      for I in Input'Range loop
         P (I) := Input (I).all'Address;
      end loop;
      return
        C_Stats
          (Id,
           Output'Length,
           First_Row,
           Input'Length,
           P,
           Output'Address,
           Row_Status'Address,
           Stats);
   end Call_Batch_Stats;
end Ricemath_Special.Bulk;

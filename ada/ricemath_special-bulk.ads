--  Bulk C ABI, with checked Ada column arrays and caller-owned statistics.
with Interfaces;
with Interfaces.C;
with System;

package Ricemath_Special.Bulk
  with SPARK_Mode => Off
is
   --  Foreign calls and floating point records are not proved.
   subtype C_Int is Interfaces.C.int;
   subtype Size is Interfaces.C.size_t;
   subtype U64 is Interfaces.Unsigned_64;
   subtype Double is Interfaces.C.double;
   type Values is array (Positive range <>) of aliased Double;
   type Statuses is array (Positive range <>) of aliased C_Int;
   type Column is access all Values;
   type Columns is array (Positive range <>) of Column;
   function Function_Count return C_Int
   with Import, Convention => C, External_Name => "rm_special_function_count";
   function Function_Arity (Id : C_Int) return C_Int
   with Import, Convention => C, External_Name => "rm_special_function_arity";
   procedure Function_Name (Id : C_Int; Name : out Text; Status : out C_Int);
   --  Status is zero on success; unknown IDs give a nonzero status.
   function Call_Batch
     (Id         : C_Int;
      Input      : Columns;
      Output     : out Values;
      Row_Status : out Statuses) return C_Int;
   --  Every column and Row_Status must have Output'Length entries.
   --  Returns 1 for a shape error before calling C. Per-row failures are
   --  returned in Row_Status; the C status of the call itself is returned.
   type Summary_State is array (1 .. 10) of U64 with Convention => C;
   type Summary is record
      State : Summary_State := [others => 0];
   end record
   with Convention => C;
   type Summary_Values is record
      Count, Failed : U64;
      Mean, Std_Dev : Double;
      Min_Row       : U64;
      Min           : Double;
      Max_Row       : U64;
      Max           : Double;
   end record
   with Convention => C;
   type Limit is record
      Threshold          : Double;
      Below, At_Or_Above : U64 := 0;
   end record
   with Convention => C;
   type Bulk_Stats is record
      Struct_Size            : Size := 0;
      Total                  : System.Address := System.Null_Address;
      N_Limits               : Size := 0;
      Limits                 : System.Address := System.Null_Address;
      N_Bins                 : Size := 0;
      Hist_Low, Hist_High    : Double := 0.0;
      Bin_Counts             : System.Address := System.Null_Address;
      Hist_Below, Hist_Above : U64 := 0;
      N_Groups               : Size := 0;
      Groups                 : System.Address := System.Null_Address;
      N_Group_Ids            : Size := 0;
      Group_Ids              : System.Address := System.Null_Address;
   end record
   with Convention => C;
   --  Set Struct_Size to Bulk_Stats'Size / System.Storage_Unit.
   --  Referenced storage is caller-owned and must stay alive during calls.
   --  Initialize each Summary through Initialize_Summary.
   --  Limits/bin counts start
   --  at zero. Max 16 limits, 256 bins; group IDs address a uint32_t array.
   --  Group_Ids covers the whole file, including First_Row skipped entries.
   function Initialize_Summary (Item : out Summary) return C_Int;
   function Read_Summary
     (Item : Summary; Result : out Summary_Values) return C_Int
   with
     Import,
     Convention    => C,
     External_Name => "rm_special_summary" & "_values_get";
   function Call_Batch_Stats
     (Id         : C_Int;
      First_Row  : U64;
      Input      : Columns;
      Output     : out Values;
      Row_Status : out Statuses;
      Stats      : in out Bulk_Stats) return C_Int;
   function Bulk_Stats_Merge
     (Into : in out Bulk_Stats; Other : Bulk_Stats) return C_Int
   with
     Import,
     Convention    => C,
     External_Name => "rm_special_bulk_stats_merge";
end Ricemath_Special.Bulk;

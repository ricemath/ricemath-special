--  Test code: the reader of the tab-separated files of tests/fixtures/ and
--  the replay helper. The rules are those of tests/common/mod.rs.

with Ada.Containers.Indefinite_Vectors;
with Ada.Containers.Vectors;
with Ada.Strings.Unbounded;

package Fixture_Reader is

   use Ada.Strings.Unbounded;

   package Field_Vectors is new
     Ada.Containers.Vectors (Positive, Unbounded_String);

   package Row_Vectors is new
     Ada.Containers.Indefinite_Vectors
       (Positive,
        Field_Vectors.Vector,
        Field_Vectors."=");

   type Table is record
      Columns : Field_Vectors.Vector;
      Rows    : Row_Vectors.Vector;
   end record;

   type Read_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Data : Table;

         when False =>
            Line    : Natural := 0;
            Message : Unbounded_String;
      end case;
   end record;
   --  An error is a value. Message names the line (text "line N").

   function Read (Path : String) return Read_Result;
   --  Comment lines start with '#'. The first other line holds the column
   --  names. A row with another field count is an error.

   function Col (T : Table; Name : String) return Natural;
   --  The index of a column, or 0 when it is absent.

   function Num (Field : String) return Long_Float;
   --  A number field: nan, inf, -inf or decimal text.

   function Is_Absent (Field : String) return Boolean
   is (Field = "-");

   type Args is array (Positive range <>) of Long_Float;

   type Outcome (Ok : Boolean := False) is record
      Value : Long_Float := 0.0;
   end record;
   --  Ok False: the function gave an error.

   type Fixture_Function is access function (A : Args) return Outcome;

   type Report is record
      Rows, Error_Rows, X_Rows : Natural := 0;
      Failures                 : Natural := 0;
      First_Failure            : Unbounded_String;
   end record;

   function Replay
     (T    : Table;
      Name : String;
      F    : Fixture_Function;
      Unit : Long_Float := 2.0**(-52)) return Report;
   --  Runs F on every row of function Name. A value row needs
   --  |y - o| <= k * eps * scale (exact when scale is 0) and the route X
   --  check; an error row needs Ok = False. Eps is Unit: 2 ** (-52) for
   --  f64 and 2 ** (-23) for f32.

end Fixture_Reader;

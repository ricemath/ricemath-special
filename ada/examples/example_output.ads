--  The program of docs/ada.md as a function: it returns the lines that the
--  program prints. A test compares the code and the lines with the document.

package Example_Output is

   function Text return String;
   --  The printed lines, each one ended by a line feed.

end Example_Output;

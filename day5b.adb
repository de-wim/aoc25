with Ada.Text_IO; use Ada.Text_IO;
with Ada.Containers.Vectors;
with Ada.Strings; use Ada.Strings;
with Ada.Strings.Fixed; use Ada.Strings.Fixed;

procedure Day5B is
   type FreshRange is record
      Start : Long_Long_Integer;
      Stop  : Long_Long_Integer;
   end record;

   function "<" (Left, Right : FreshRange) return Boolean is
   begin
      return Left.Start < Right.Start;
   end "<";

   package RangeList is new Ada.Containers.Vectors(
      Index_Type   => Natural,
      Element_Type => FreshRange
   );

   package RangeSort is
     new RangeList.Generic_Sorting;

   function ParseRange ( Input_String : String ) return FreshRange is
      Result : FreshRange;
      Dash_Idx : Natural;
   begin
      Dash_Idx := Index(Input_String, "-");
      
      if Dash_Idx > 0 then
         begin
            Result.Start := Long_Long_Integer'Value(Input_String(Input_String'First..Dash_Idx - 1));
            Result.Stop := Long_Long_Integer'Value(Input_String(Dash_Idx + 1..Input_String'Last));
         exception
            when Constraint_Error =>
               Put_Line("Invalid format: Substrings are not valid integers.");
         end;
      end if;

      return Result;
   end ParseRange;

   File : File_Type;
   Line : String(1..80);
   Length : Natural;
   Ranges : RangeList.Vector;
   Fresh_Count : Long_Long_Integer := 0;
begin
   Open(File, In_File, "input/5.txt");
   while not End_Of_File(File) loop
      -- Read a line from the file
      Get_Line(File, Line, Length);

      -- Break out of the loop if the line is empty
      if Length = 0 then
         exit;
      end if;

      Ranges.Append(ParseRange(Line(Line'First..Length)));
   end loop;

   RangeSort.Sort(Ranges);

   if not Ranges.Is_Empty then
      declare
         Current_Ingredient : Long_Long_Integer := 0;
      begin
         for I in Ranges.First_Index .. Ranges.Last_Index loop
            declare
               Current_Range : FreshRange := Ranges(i);
            begin
               if Current_Ingredient <= Current_Range.Start then
                  Current_Ingredient := Current_Range.Start;
               end if;

               if Current_Ingredient <= Current_Range.Stop then
                  Fresh_Count := Fresh_Count + (Current_Range.Stop - Current_Ingredient + 1);
                  Current_Ingredient := Current_Range.Stop + 1;
               end if;
            end;
         end loop;
      end;
   end if;

   Put_Line(Fresh_Count'Image);
end Day5B;

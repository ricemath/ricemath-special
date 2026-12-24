*> Data of the -U calls. COPY it in WORKING-STORAGE, after RMSTATUS and RMDETAIL.
*> Set RM-U-VALUE(i) and RM-U-SD(i) for each input, in the order of the plain call,
*> then PERFORM RM-<NAME>-U (the paragraphs are in rmuncert-proc.cpy; COPY that file
*> in the PROCEDURE DIVISION, and COPY RMUNCERT-NOTE there too).
*> A standard deviation of 0 is an exact input.
*> Kinds added by the -U calls (see ricemath_special_uncertain.h).
       78 RM-INVALID-CORRELATION    VALUE 7.
       78 RM-UNAVAILABLE            VALUE 8.
*> Kinds of the note.
       78 RM-NOTE-NEAR-LIMIT        VALUE 1.
       78 RM-NOTE-UNAVAILABLE       VALUE 2.
       01 RM-U-IN.
          05 RM-U-INPUT OCCURS 3.
             10 RM-U-VALUE             COMP-2.
             10 RM-U-SD                COMP-2.
*> Result of a -U call: valid only when RM-U-STATUS is 0.
       01 RM-U-OUT.
          05 RM-U-RESULT               COMP-2.
          05 RM-U-RESULT-SD            COMP-2.
          05 RM-U-NOTE                 BINARY-LONG.
          05 FILLER                    BINARY-LONG.
       01 RM-U-GRAD.
          05 RM-U-SLOPE                COMP-2 OCCURS 3.
       01 RM-U-STATUS                  BINARY-LONG.
*> Integer order n of expint_en and polygamma: set it before PERFORM.
       01 RM-U-ORDER                   BINARY-LONG UNSIGNED.
       01 RM-U-SHIFT                   BINARY-LONG.
       01 RM-U-COUNT                   BINARY-LONG.
       01 RM-U-NULL                    USAGE POINTER.
       01 RM-U-NAME                    PIC X(32).
*> The note field. RM-U-NOTE-KIND: 0 nothing, 1 near_limit, 2 unavailable.
*> RM-U-NOTE-INPUT is the position of the input (0 when no input is named).
       01 RM-U-NOTE-KIND               BINARY-LONG.
       01 RM-U-NOTE-INPUT              BINARY-LONG.
       01 RM-U-NOTE-TEXT               PIC X(96).
       01 RM-U-TEXT-PTR                USAGE POINTER.
       01 RM-U-TEXT-C                  PIC X(96) BASED.
       01 RM-U-TEXT-N                  BINARY-LONG.
       01 RM-U-POS-EDIT                PIC 9.

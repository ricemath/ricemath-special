*> Replays the results file of the fixtures (hex bits of inputs and results) through the C
*> library with CALL. The path is the first argument or RICEMATH_SPECIAL_RESULTS.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. REPLAY.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT RES ASSIGN TO DYNAMIC WS-PATH
               ORGANIZATION LINE SEQUENTIAL FILE STATUS WS-FS.
       DATA DIVISION.
       FILE SECTION.
       FD RES.
       01 RES-LINE PIC X(400).
       WORKING-STORAGE SECTION.
       01 WS-PATH      PIC X(512).
       01 WS-FS        PIC XX.
       01 WS-TAB       PIC X VALUE X"09".
       01 WS-TAG       PIC X(8).
       01 WS-PREC      PIC X(8).
       01 WS-NAME      PIC X(40).
       01 WS-SRC       PIC X(40).
       01 WS-INS       PIC X(120).
       01 WS-ST        PIC X(12).
       01 WS-BITS      PIC X(24).
       01 WS-FLD       PIC X(40).
       01 WS-HEX3.
          05 WS-HEX    PIC X(16) OCCURS 4.
       01 WS-A         COMP-2 OCCURS 4.
       01 WS-N         BINARY-LONG UNSIGNED.
       01 WS-R64       COMP-2.
       01 WS-R32       COMP-1.
       01 WS-RC        BINARY-LONG.
       01 WS-EXPECT    BINARY-LONG.
       01 WS-F32       BINARY-LONG.
       01 WS-UNKNOWN   BINARY-LONG.
       01 WS-ROWS      BINARY-LONG VALUE 0.
       01 WS-FAILS     BINARY-LONG VALUE 0.
       01 WS-END       BINARY-LONG VALUE -1.
       01 WS-I         BINARY-LONG.
       01 WS-K         BINARY-LONG.
       01 WS-V         BINARY-LONG.
       01 WS-W         BINARY-LONG.
       01 WS-X         BINARY-LONG.
       01 WS-GOT       PIC X(16).
       01 WS-DIGITS    PIC X(16) VALUE "0123456789abcdef".
       01 WS-BUF8.
          05 WS-BYTE   PIC X OCCURS 8.
       01 WS-DBL REDEFINES WS-BUF8 COMP-2.
       01 WS-REV.
          05 WS-RBYTE  PIC X OCCURS 8.
       01 WS-REVD REDEFINES WS-REV COMP-2.
       COPY RMSTATUS.
       COPY RMDETAIL.
       PROCEDURE DIVISION.
       MAIN.
           ACCEPT WS-PATH FROM ARGUMENT-VALUE
           IF WS-PATH = SPACES
               ACCEPT WS-PATH FROM ENVIRONMENT "RICEMATH_SPECIAL_RESULTS"
           END-IF
           OPEN INPUT RES
           IF WS-FS NOT = "00"
               DISPLAY "replay: cannot open the results file"
               MOVE 2 TO RETURN-CODE
               STOP RUN
           END-IF
           PERFORM UNTIL 1 = 0
               READ RES AT END EXIT PERFORM END-READ
               IF RES-LINE(1:4) = "END "
                   MOVE FUNCTION NUMVAL(RES-LINE(5:)) TO WS-END
               ELSE
                   PERFORM ONE-ROW
               END-IF
           END-PERFORM
           CLOSE RES
           DISPLAY "replay: " WS-ROWS " rows, " WS-FAILS " failures"
           IF WS-FAILS NOT = 0 OR WS-ROWS NOT = WS-END
               DISPLAY "replay: FAILED (rows expected " WS-END ")"
               MOVE 1 TO RETURN-CODE
           ELSE
               DISPLAY "replay: ok"
           END-IF
           STOP RUN.

       ONE-ROW.
           ADD 1 TO WS-ROWS
           MOVE SPACES TO WS-INS WS-ST WS-BITS WS-FLD WS-HEX3
           UNSTRING RES-LINE DELIMITED BY WS-TAB INTO WS-TAG WS-PREC
               WS-NAME WS-SRC WS-INS WS-ST WS-BITS WS-FLD
           UNSTRING WS-INS DELIMITED BY "," INTO WS-HEX(1) WS-HEX(2) WS-HEX(3) WS-HEX(4)
           MOVE 0 TO WS-F32 WS-UNKNOWN WS-RC
           IF WS-PREC = "f32" MOVE 1 TO WS-F32 END-IF
           PERFORM VARYING WS-I FROM 1 BY 1 UNTIL WS-I > 4
               MOVE 0 TO WS-A(WS-I)
               IF WS-HEX(WS-I) NOT = SPACES
                   PERFORM HEX-TO-DOUBLE
                   MOVE WS-DBL TO WS-A(WS-I)
               END-IF
           END-PERFORM
           MOVE WS-A(1) TO WS-N
           MOVE FUNCTION NUMVAL(WS-ST) TO WS-EXPECT
           MOVE 0 TO WS-R64 WS-R32
           INITIALIZE RM-DETAIL
           PERFORM CALL-IT
           IF WS-UNKNOWN = 1
               DISPLAY "replay: unknown function " FUNCTION TRIM(WS-NAME)
               ADD 1 TO WS-FAILS
           ELSE
               PERFORM CHECK-ROW
           END-IF.

       CALL-IT.
           COPY dispatch.

       CHECK-ROW.
           IF WS-RC NOT = WS-EXPECT
               DISPLAY "replay: " FUNCTION TRIM(WS-SRC) " " FUNCTION TRIM(WS-NAME)
                   " status " WS-RC " expected " WS-EXPECT
               ADD 1 TO WS-FAILS
           ELSE
               IF WS-EXPECT = 0
                   PERFORM DOUBLE-TO-HEX
                   IF WS-GOT NOT = WS-BITS(1:16)
                       DISPLAY "replay: " FUNCTION TRIM(WS-SRC) " "
                           FUNCTION TRIM(WS-NAME) " bits " WS-GOT " expected "
                           WS-BITS(1:16)
                       ADD 1 TO WS-FAILS
                   END-IF
               ELSE
                   INSPECT RM-DETAIL-FIELD REPLACING ALL X"00" BY SPACE
                   IF WS-FLD NOT = "-"
                      AND FUNCTION TRIM(RM-DETAIL-FIELD) NOT = FUNCTION TRIM(WS-FLD)
                       DISPLAY "replay: " FUNCTION TRIM(WS-SRC) " field "
                           FUNCTION TRIM(RM-DETAIL-FIELD) " expected "
                           FUNCTION TRIM(WS-FLD)
                       ADD 1 TO WS-FAILS
                   END-IF
               END-IF
           END-IF.

*> WS-HEX(WS-I) is the big-endian hex of an IEEE double; WS-DBL gets the (little-endian) bytes.
       HEX-TO-DOUBLE.
           PERFORM VARYING WS-K FROM 1 BY 1 UNTIL WS-K > 8
               COMPUTE WS-V = FUNCTION ORD(WS-HEX(WS-I)(2 * WS-K - 1:1)) - 1
               PERFORM DIGIT-VALUE
               MOVE WS-V TO WS-W
               COMPUTE WS-V = FUNCTION ORD(WS-HEX(WS-I)(2 * WS-K:1)) - 1
               PERFORM DIGIT-VALUE
               COMPUTE WS-V = WS-W * 16 + WS-V
               MOVE FUNCTION CHAR(WS-V + 1) TO WS-BYTE(9 - WS-K)
           END-PERFORM.

*> In: WS-V = character code of a hex digit. Out: WS-V = its value.
       DIGIT-VALUE.
           IF WS-V >= 97
               SUBTRACT 87 FROM WS-V
           ELSE
               SUBTRACT 48 FROM WS-V
           END-IF.

       DOUBLE-TO-HEX.
           MOVE WS-R64 TO WS-DBL
           PERFORM VARYING WS-K FROM 1 BY 1 UNTIL WS-K > 8
               COMPUTE WS-V = FUNCTION ORD(WS-BYTE(9 - WS-K)) - 1
               DIVIDE WS-V BY 16 GIVING WS-W REMAINDER WS-X
               MOVE WS-DIGITS(WS-W + 1:1) TO WS-GOT(2 * WS-K - 1:1)
               MOVE WS-DIGITS(WS-X + 1:1) TO WS-GOT(2 * WS-K:1)
           END-PERFORM.

*> Replays tests/data/distributions/distributions.tsv through the C library with CALL
*> and tests one invalid input. The data folder is the first argument or RICEMATH_SPECIAL_DATA.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. DISTRIBUTIONS.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT RES ASSIGN TO DYNAMIC WS-PATH
               ORGANIZATION LINE SEQUENTIAL FILE STATUS WS-FS.
       DATA DIVISION.
       FILE SECTION.
       FD RES.
       01 RES-LINE PIC X(1024).
       WORKING-STORAGE SECTION.
       01 WS-DIR       PIC X(400).
       01 WS-PATH      PIC X(512).
       01 WS-FS        PIC XX.
       01 WS-TAB       PIC X VALUE X"09".
       01 WS-NAME      PIC X(40).
       01 WS-C2        PIC X(64).
       01 WS-C3        PIC X(64).
       01 WS-C4        PIC X(64).
       01 WS-C5        PIC X(64).
       01 WS-C6        PIC X(64).
       01 WS-C7        PIC X(64).
       01 WS-C8        PIC X(64).
       01 WS-A         COMP-2 OCCURS 3.
       01 WS-N         BINARY-LONG UNSIGNED VALUE 0.
       01 WS-R64       COMP-2.
       01 WS-R32       COMP-1.
       01 WS-RC        BINARY-LONG.
       01 WS-F32       BINARY-LONG VALUE 0.
       01 WS-UNKNOWN   BINARY-LONG VALUE 0.
       01 WS-ROWS      BINARY-LONG VALUE 0.
       01 WS-ERRS      BINARY-LONG VALUE 0.
       01 WS-FAILS     BINARY-LONG VALUE 0.
       01 WS-WANT      COMP-2.
       01 WS-TOL       COMP-2.
       01 WS-ERR       COMP-2.
       01 WS-CELL      PIC X(64).
       01 WS-BUF8.
          05 WS-BYTE   PIC X OCCURS 8.
       01 WS-DBL REDEFINES WS-BUF8 COMP-2.
       COPY RMSTATUS.
       COPY RMDETAIL.
       PROCEDURE DIVISION.
       MAIN.
           ACCEPT WS-DIR FROM ARGUMENT-VALUE
           IF WS-DIR = SPACES
               ACCEPT WS-DIR FROM ENVIRONMENT "RICEMATH_SPECIAL_DATA"
           END-IF
           IF WS-DIR = SPACES
               MOVE "tests/data" TO WS-DIR
           END-IF
           STRING FUNCTION TRIM(WS-DIR) "/distributions/distributions.tsv"
               DELIMITED BY SIZE INTO WS-PATH
           OPEN INPUT RES
           IF WS-FS NOT = "00"
               DISPLAY "distributions: cannot open the reference file"
               MOVE 2 TO RETURN-CODE
               STOP RUN
           END-IF
           PERFORM UNTIL 1 = 0
               READ RES AT END EXIT PERFORM END-READ
               IF RES-LINE(1:1) NOT = "#" AND RES-LINE(1:8) NOT = "function"
                   PERFORM ONE-ROW
               END-IF
           END-PERFORM
           CLOSE RES
           PERFORM INVALID-INPUT
           DISPLAY "distributions: " WS-ROWS " rows, " WS-ERRS " invalid, "
               WS-FAILS " failures"
           IF WS-FAILS NOT = 0 OR WS-ROWS < 1000 OR WS-ERRS < 1
               DISPLAY "distributions: FAILED"
               MOVE 1 TO RETURN-CODE
           ELSE
               DISPLAY "distributions: ok"
           END-IF
           STOP RUN.

       ONE-ROW.
           MOVE SPACES TO WS-NAME WS-C2 WS-C3 WS-C4 WS-C5 WS-C6 WS-C7 WS-C8
           UNSTRING RES-LINE DELIMITED BY WS-TAB INTO WS-NAME WS-C2 WS-C3
               WS-C4 WS-C5 WS-C6 WS-C7 WS-C8
           MOVE 0.5 TO WS-A(1) WS-A(2) WS-A(3)
           MOVE WS-C2 TO WS-CELL
           IF WS-C2 NOT = "-" PERFORM PARSE-CELL MOVE WS-DBL TO WS-A(1) END-IF
           MOVE WS-C3 TO WS-CELL
           IF WS-C3 NOT = "-" PERFORM PARSE-CELL MOVE WS-DBL TO WS-A(2) END-IF
           MOVE WS-C4 TO WS-CELL
           IF WS-C4 NOT = "-" PERFORM PARSE-CELL MOVE WS-DBL TO WS-A(3) END-IF
           MOVE 0 TO WS-R64 WS-RC WS-UNKNOWN
           INITIALIZE RM-DETAIL
           PERFORM CALL-IT
           IF WS-UNKNOWN = 1
               DISPLAY "distributions: unknown function " FUNCTION TRIM(WS-NAME)
               ADD 1 TO WS-FAILS
           ELSE
               PERFORM CHECK-ROW
           END-IF.

       CALL-IT.
           COPY dispatch.

       CHECK-ROW.
           IF WS-C8 NOT = "-"
               ADD 1 TO WS-ERRS
               IF WS-RC = 0
                   DISPLAY "distributions: " FUNCTION TRIM(WS-NAME) " accepted a bad row"
                   ADD 1 TO WS-FAILS
               END-IF
           ELSE
               ADD 1 TO WS-ROWS
               MOVE FUNCTION NUMVAL-F(WS-C5) TO WS-WANT
               MOVE FUNCTION NUMVAL-F(WS-C7) TO WS-TOL
               IF WS-WANT = 0
                   COMPUTE WS-ERR = FUNCTION ABS(WS-R64)
               ELSE
                   COMPUTE WS-ERR = FUNCTION ABS((WS-R64 - WS-WANT) / WS-WANT)
               END-IF
               IF WS-RC NOT = 0 OR WS-ERR > WS-TOL
                   DISPLAY "distributions: " FUNCTION TRIM(WS-NAME) " " WS-R64
                       " expected " WS-WANT
                   ADD 1 TO WS-FAILS
               END-IF
           END-IF.

*> In: WS-CELL, a number, nan, inf or -inf. Out: WS-DBL. The IEEE bytes are set by hand.
       PARSE-CELL.
           IF WS-CELL(1:3) = "nan" OR WS-CELL(1:3) = "inf" OR WS-CELL(1:4) = "-inf"
               MOVE ALL X"00" TO WS-BUF8
               IF WS-CELL(1:3) = "nan"
                   MOVE X"F8" TO WS-BYTE(7)
               ELSE
                   MOVE X"F0" TO WS-BYTE(7)
               END-IF
               IF WS-CELL(1:4) = "-inf"
                   MOVE X"FF" TO WS-BYTE(8)
               ELSE
                   MOVE X"7F" TO WS-BYTE(8)
               END-IF
           ELSE
               MOVE FUNCTION NUMVAL-F(WS-CELL) TO WS-DBL
           END-IF.

*> Given a degrees of freedom that is not positive, when chi2_cdf runs, then the status is not 0.
       INVALID-INPUT.
           MOVE 1 TO WS-A(1)
           MOVE -1 TO WS-A(2)
           INITIALIZE RM-DETAIL
           CALL "rm_special_chi2_cdf" USING BY VALUE WS-A(1) BY VALUE WS-A(2)
               BY REFERENCE WS-R64 BY REFERENCE RM-DETAIL RETURNING WS-RC
           IF WS-RC = 0
               DISPLAY "distributions: a negative degrees of freedom was accepted"
               ADD 1 TO WS-FAILS
           END-IF.

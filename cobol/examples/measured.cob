*> Plain and -U call side by side. Build: see cobol/README.md. Ends with return code 0
*> when the value of the -U call has the bits of the plain call and the note works.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MEASURED.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 WS-X          COMP-2.
       01 WS-PLAIN      COMP-2.
       01 WS-RC         BINARY-LONG.
       01 WS-FAILS      BINARY-LONG VALUE 0.
       01 WS-SHOW       PIC -9.9(10).
       COPY RMSTATUS.
       COPY RMDETAIL.
       COPY RMUNCERT.
       PROCEDURE DIVISION.
       MAIN.
*> Plain call: no uncertainty.
           MOVE 2.5 TO WS-X
           CALL "rm_special_gamma" USING BY VALUE WS-X
               BY REFERENCE WS-PLAIN BY REFERENCE RM-DETAIL
               RETURNING WS-RC
           MOVE WS-PLAIN TO WS-SHOW
           DISPLAY "plain gamma(2.5) = " WS-SHOW " status " WS-RC
*> The same call with a measured number: value 2.5, std_dev 0.1.
           MOVE 2.5 TO RM-U-VALUE(1)
           MOVE 0.1 TO RM-U-SD(1)
           PERFORM RM-GAMMA-U
           MOVE RM-U-RESULT TO WS-SHOW
           DISPLAY "-U    gamma(2.5) = " WS-SHOW " status " RM-U-STATUS
           MOVE RM-U-RESULT-SD TO WS-SHOW
           DISPLAY "-U    std_dev    = " WS-SHOW
           IF WS-RC NOT = 0 OR RM-U-STATUS NOT = 0
              OR RM-U-RESULT NOT = WS-PLAIN OR RM-U-NOTE-KIND NOT = 0
               DISPLAY "FAIL: plain and -U calls differ"
               ADD 1 TO WS-FAILS
           END-IF
*> Test the note: x is 0.01 with std_dev 0.01, near the limit of the range.
           MOVE 2.0 TO RM-U-VALUE(1)
           MOVE 0 TO RM-U-SD(1)
           MOVE 0.01 TO RM-U-VALUE(2)
           MOVE 0.01 TO RM-U-SD(2)
           PERFORM RM-GAMMA-P-U
           IF RM-U-STATUS = 0 AND RM-U-NOTE-KIND = 1
               DISPLAY "note: " FUNCTION TRIM(RM-U-NOTE-TEXT)
           ELSE
               DISPLAY "FAIL: no near_limit note"
               ADD 1 TO WS-FAILS
           END-IF
           IF WS-FAILS = 0
               DISPLAY "example: ok"
               MOVE 0 TO RETURN-CODE
           ELSE
               MOVE 1 TO RETURN-CODE
           END-IF
           STOP RUN.
       COPY RMUNCERT-NOTE.
       COPY rmuncert-proc.

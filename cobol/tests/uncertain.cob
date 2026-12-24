*> Scenarios of the -U calls: plain call keeps its bits, bad std_dev, near_limit,
*> jump unavailable, and the reference table (path: first argument or
*> RICEMATH_SPECIAL_UNCERTAIN_REFERENCE). Ends with "uncertain: ok" and code 0.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. UNCERTAIN.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT REF ASSIGN TO DYNAMIC WS-PATH
               ORGANIZATION LINE SEQUENTIAL FILE STATUS WS-FS.
       DATA DIVISION.
       FILE SECTION.
       FD REF.
       01 REF-LINE PIC X(1000).
       WORKING-STORAGE SECTION.
       01 WS-PATH      PIC X(512).
       01 WS-FS        PIC XX.
       01 WS-TAB       PIC X VALUE X"09".
       01 WS-NAME      PIC X(60).
       01 WS-BASE      PIC X(60).
       01 WS-XS        PIC X(200).
       01 WS-VS        PIC X(200).
       01 WS-DS        PIC X(200).
       01 WS-TOKS.
          05 WS-TOK    PIC X(80) OCCURS 3.
       01 WS-ONE       PIC X(80).
       01 WS-MANT      PIC X(30).
       01 WS-EXPO      PIC X(10).
       01 WS-CAT       PIC X(60).
       01 WS-NUM       COMP-2.
       01 WS-XV        COMP-2 OCCURS 3.
       01 WS-DV        COMP-2 OCCURS 3.
       01 WS-DNAN      BINARY-LONG OCCURS 3.
       01 WS-V         COMP-2.
       01 WS-PLAIN     COMP-2.
       01 WS-RC        BINARY-LONG.
       01 WS-ROWS      BINARY-LONG VALUE 0.
       01 WS-FAILS     BINARY-LONG VALUE 0.
       01 WS-I         BINARY-LONG.
       01 WS-N         BINARY-LONG.
       01 WS-K         BINARY-LONG.
       01 WS-KIND      BINARY-LONG.
       01 WS-LABEL     PIC X(60).
       01 WS-BAD       COMP-2 OCCURS 3.
       01 WS-INFB.
          05 FILLER    PIC X(6) VALUE LOW-VALUES.
          05 FILLER    PIC X VALUE X"F0".
          05 FILLER    PIC X VALUE X"7F".
       01 WS-INF REDEFINES WS-INFB COMP-2.
       01 WS-NANB.
          05 FILLER    PIC X(6) VALUE LOW-VALUES.
          05 FILLER    PIC X VALUE X"F8".
          05 FILLER    PIC X VALUE X"7F".
       01 WS-NAN REDEFINES WS-NANB COMP-2.
       01 WS-DIFF      COMP-2.
       01 WS-LIM       COMP-2.
       COPY RMSTATUS.
       COPY RMDETAIL.
       COPY RMUNCERT.
       PROCEDURE DIVISION.
       MAIN.
           PERFORM SCEN-PLAIN
           PERFORM SCEN-BAD-STD-DEV
           PERFORM SCEN-NEAR-LIMIT
           PERFORM SCEN-JUMP
           PERFORM SCEN-TABLE
           IF WS-FAILS NOT = 0
               DISPLAY "uncertain: " WS-FAILS " failures"
               MOVE 1 TO RETURN-CODE
           ELSE
               DISPLAY "uncertain: ok"
           END-IF
           STOP RUN.

       FAIL.
           DISPLAY "FAIL: " FUNCTION TRIM(WS-LABEL)
           ADD 1 TO WS-FAILS.

*> Given a plain and a -U call, then the value has the bits of the plain result.
       SCEN-PLAIN.
           MOVE 2.5 TO WS-V
           CALL "rm_special_gamma" USING BY VALUE WS-V
               BY REFERENCE WS-PLAIN BY REFERENCE RM-DETAIL
               RETURNING WS-RC
           MOVE 2.5 TO RM-U-VALUE(1)
           MOVE 0.01 TO RM-U-SD(1)
           PERFORM RM-GAMMA-U
           MOVE "plain resolves: same bits" TO WS-LABEL
           IF WS-RC NOT = 0 OR RM-U-STATUS NOT = 0
              OR RM-U-RESULT NOT = WS-PLAIN OR RM-U-NOTE-KIND NOT = 0
               PERFORM FAIL
           END-IF
           MOVE 0 TO RM-U-SD(1)
           PERFORM RM-GAMMA-U
           MOVE "exact input gives std_dev 0" TO WS-LABEL
           IF RM-U-RESULT-SD NOT = 0 PERFORM FAIL END-IF.

*> Given a std_dev that is negative, infinite or NaN, then the error names std_dev.
       SCEN-BAD-STD-DEV.
           MOVE -1 TO WS-BAD(1)
           MOVE WS-INF TO WS-BAD(2)
           MOVE WS-NAN TO WS-BAD(3)
           PERFORM VARYING WS-I FROM 1 BY 1 UNTIL WS-I > 3
               MOVE 2.5 TO RM-U-VALUE(1)
               MOVE WS-BAD(WS-I) TO RM-U-SD(1)
               INITIALIZE RM-DETAIL
               PERFORM RM-GAMMA-U
               INSPECT RM-DETAIL-FIELD REPLACING ALL X"00" BY SPACE
               DIVIDE RM-U-STATUS BY 256 GIVING WS-K REMAINDER WS-KIND
               MOVE "bad std_dev names std_dev" TO WS-LABEL
               IF WS-KIND NOT = RM-INVALID-INPUT
                  OR FUNCTION TRIM(RM-DETAIL-FIELD) NOT = "std_dev"
                   PERFORM FAIL
               END-IF
           END-PERFORM.

*> Given x within 2 std_dev of its limit, then the status is 0 and the note names x.
       SCEN-NEAR-LIMIT.
           MOVE 2.0 TO RM-U-VALUE(1)
           MOVE 0 TO RM-U-SD(1)
           MOVE 0.01 TO RM-U-VALUE(2)
           MOVE 0.01 TO RM-U-SD(2)
           PERFORM RM-GAMMA-P-U
           MOVE "near_limit: status and note" TO WS-LABEL
           IF RM-U-STATUS NOT = 0 OR RM-U-NOTE-KIND NOT = 1
              OR RM-U-NOTE-INPUT NOT = 2
              OR RM-U-RESULT-SD NOT > 0
               PERFORM FAIL
           END-IF
           MOVE "near_limit: note text" TO WS-LABEL
           IF RM-U-NOTE-TEXT(1:10) NOT = "near_limit"
              OR FUNCTION TRIM(RM-U-NOTE-TEXT(
                 FUNCTION LENGTH(FUNCTION TRIM(RM-U-NOTE-TEXT)) - 8:)) NOT
                 = "(input 2)"
               PERFORM FAIL
           END-IF.

*> Given a jump where the only output is unavailable, then the call gives kind 8.
       SCEN-JUMP.
           MOVE -1.01 TO RM-U-VALUE(1)
           MOVE 0.01 TO RM-U-SD(1)
           PERFORM RM-DIGAMMA-U
           DIVIDE RM-U-STATUS BY 256 GIVING WS-K REMAINDER WS-KIND
           MOVE "jump: only output unavailable" TO WS-LABEL
           IF WS-KIND NOT = RM-UNAVAILABLE PERFORM FAIL END-IF.

       SCEN-TABLE.
           ACCEPT WS-PATH FROM ARGUMENT-VALUE
           IF WS-PATH = SPACES
               ACCEPT WS-PATH FROM ENVIRONMENT
                   "RICEMATH_SPECIAL_UNCERTAIN_REFERENCE"
           END-IF
           OPEN INPUT REF
           MOVE "reference table: open" TO WS-LABEL
           IF WS-FS NOT = "00"
               PERFORM FAIL
           ELSE
               PERFORM UNTIL 1 = 0
                   READ REF AT END EXIT PERFORM END-READ
                   IF REF-LINE(1:1) NOT = "#"
                       PERFORM TABLE-ROW
                   END-IF
               END-PERFORM
               CLOSE REF
               MOVE "reference table: rows compared" TO WS-LABEL
               IF WS-ROWS < 50 PERFORM FAIL END-IF
           END-IF.

       TABLE-ROW.
           MOVE SPACES TO WS-NAME WS-XS WS-VS WS-DS WS-TOKS
           UNSTRING REF-LINE DELIMITED BY WS-TAB INTO WS-NAME WS-XS
               WS-VS WS-DS
           MOVE 0 TO WS-N
           INSPECT WS-NAME TALLYING WS-N FOR ALL "_propagate"
           IF WS-N = 1
               MOVE SPACES TO WS-BASE
               UNSTRING WS-NAME DELIMITED BY "_propagate" INTO WS-BASE
               PERFORM TABLE-CALL
           END-IF.

       TABLE-CALL.
           MOVE FUNCTION TRIM(WS-BASE) TO RM-U-NAME
           MOVE SPACES TO WS-TOKS
           UNSTRING WS-XS DELIMITED BY "|" INTO WS-TOK(1) WS-TOK(2)
               WS-TOK(3) TALLYING IN WS-N
           PERFORM VARYING WS-I FROM 1 BY 1 UNTIL WS-I > 3
               MOVE 0 TO RM-U-VALUE(WS-I)
               MOVE 0.01 TO RM-U-SD(WS-I)
               IF WS-TOK(WS-I) NOT = SPACES
                   MOVE WS-TOK(WS-I) TO WS-ONE
                   PERFORM PARSE-NUM
                   MOVE WS-NUM TO RM-U-VALUE(WS-I)
               END-IF
           END-PERFORM
           MOVE WS-VS TO WS-ONE
           PERFORM PARSE-NUM
           MOVE WS-NUM TO WS-V
           MOVE SPACES TO WS-TOKS
           UNSTRING WS-DS DELIMITED BY "|" INTO WS-TOK(1) WS-TOK(2)
               WS-TOK(3)
           PERFORM VARYING WS-I FROM 1 BY 1 UNTIL WS-I > 3
               MOVE 1 TO WS-DNAN(WS-I)
               IF WS-TOK(WS-I) NOT = SPACES AND WS-TOK(WS-I) NOT = "-"
                   MOVE 0 TO WS-DNAN(WS-I)
                   MOVE WS-TOK(WS-I) TO WS-ONE
                   PERFORM PARSE-NUM
                   MOVE WS-NUM TO WS-DV(WS-I)
               END-IF
           END-PERFORM
           MOVE 0 TO RM-U-SHIFT
           PERFORM RM-BY-NAME-U
           IF RM-U-STATUS = 0
               ADD 1 TO WS-ROWS
               MOVE FUNCTION TRIM(WS-BASE) TO WS-LABEL
               MOVE RM-U-RESULT TO WS-NUM
               COMPUTE WS-DIFF = FUNCTION ABS(WS-NUM - WS-V)
               COMPUTE WS-LIM = 1.0E-12 * FUNCTION MAX(FUNCTION ABS(WS-V)
                   1.0E-300)
               IF RM-U-RESULT NOT = WS-V AND WS-DIFF > WS-LIM
                   PERFORM FAIL
               END-IF
               IF RM-U-NOTE-KIND = 0
                   PERFORM VARYING WS-I FROM 1 BY 1 UNTIL WS-I > RM-U-COUNT
                       COMPUTE WS-K = WS-I + RM-U-SHIFT
                       IF WS-DNAN(WS-K) = 0
                           COMPUTE WS-DIFF = FUNCTION ABS(
                               RM-U-SLOPE(WS-I) - WS-DV(WS-K))
                           COMPUTE WS-LIM = 1.0E-6 * FUNCTION ABS(WS-DV(WS-K))
                               + 1.0E-12
                           IF WS-DIFF > WS-LIM
                               DISPLAY "gradient " WS-I " of "
                                   FUNCTION TRIM(WS-BASE)
                               PERFORM FAIL
                           END-IF
                       END-IF
                   END-PERFORM
               END-IF
           END-IF.

       RM-BY-NAME-U.
           COPY rmuncert-byname.

*> WS-ONE is a decimal text, perhaps with an exponent. WS-NUM is its number.
*> The mantissa keeps 30 characters: the error is below 1e-28.
       PARSE-NUM.
           MOVE SPACES TO WS-MANT WS-EXPO
           UNSTRING WS-ONE DELIMITED BY "e" OR "E" OR SPACE
               INTO WS-MANT WS-EXPO
           IF WS-EXPO = SPACES
               MOVE FUNCTION NUMVAL-F(WS-MANT) TO WS-NUM
           ELSE
               MOVE SPACES TO WS-CAT
               STRING FUNCTION TRIM(WS-MANT) "E" FUNCTION TRIM(WS-EXPO)
                   DELIMITED BY SIZE INTO WS-CAT
               MOVE FUNCTION NUMVAL-F(WS-CAT) TO WS-NUM
           END-IF.
       COPY RMUNCERT-NOTE.
       COPY rmuncert-proc.

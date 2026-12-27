*> Replays the reference files of tests/data (bessel_real/ik.tsv, bessel_real/jy.tsv and
*> bessel_zeros/zeros.tsv) through the C library with CALL, and tests invalid input.
*> The data folder is the first argument or RICEMATH_SPECIAL_DATA.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. BESSEL-REAL.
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
       01 WS-NU        COMP-2.
       01 WS-X         COMP-2.
       01 WS-ZN        BINARY-LONG UNSIGNED.
       01 WS-ZK        BINARY-LONG UNSIGNED.
       01 WS-R64       COMP-2.
       01 WS-RC        BINARY-LONG.
       01 WS-KIND      BINARY-LONG.
       01 WS-UNKNOWN   BINARY-LONG VALUE 0.
       01 WS-ANSWERED  BINARY-LONG VALUE 0.
       01 WS-REFUSED   BINARY-LONG VALUE 0.
       01 WS-ZEROS     BINARY-LONG VALUE 0.
       01 WS-FAILS     BINARY-LONG VALUE 0.
       01 WS-WANT      COMP-2.
       01 WS-BOUND     COMP-2.
       01 WS-ERR       COMP-2.
       01 WS-DIFF      COMP-2.
       01 WS-HAVE      BINARY-LONG.
       01 WS-COL       BINARY-LONG.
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
           PERFORM REPLAY-IK
           PERFORM REPLAY-JY
           PERFORM REPLAY-ZEROS
           PERFORM INVALID-INPUT
           DISPLAY "bessel_real: " WS-ANSWERED " values, " WS-REFUSED
               " refused, " WS-ZEROS " zeros, " WS-FAILS " failures"
           IF WS-FAILS NOT = 0 OR WS-ANSWERED < 1200 OR WS-REFUSED < 100
               OR WS-ZEROS < 3000
               DISPLAY "bessel_real: FAILED"
               MOVE 1 TO RETURN-CODE
           ELSE
               DISPLAY "bessel_real: ok"
           END-IF
           STOP RUN.

       OPEN-FILE.
           OPEN INPUT RES
           IF WS-FS NOT = "00"
               DISPLAY "bessel_real: cannot open " FUNCTION TRIM(WS-PATH)
               MOVE 2 TO RETURN-CODE
               STOP RUN
           END-IF.

       REPLAY-IK.
           STRING FUNCTION TRIM(WS-DIR) "/bessel_real/ik.tsv"
               DELIMITED BY SIZE INTO WS-PATH
           PERFORM OPEN-FILE
           PERFORM UNTIL 1 = 0
               READ RES AT END EXIT PERFORM END-READ
               IF RES-LINE(1:1) NOT = "#" AND RES-LINE(1:8) NOT = "function"
                   PERFORM IK-ROW
               END-IF
           END-PERFORM
           CLOSE RES.

       IK-ROW.
           MOVE SPACES TO WS-NAME WS-C2 WS-C3 WS-C4 WS-C5 WS-C6 WS-C7
           UNSTRING RES-LINE DELIMITED BY WS-TAB INTO WS-NAME WS-C2 WS-C3
               WS-C4 WS-C5 WS-C6 WS-C7
           IF WS-NAME(1:12) = "bessel_ik_nu"
               EXIT PARAGRAPH
           END-IF
           MOVE FUNCTION NUMVAL-F(WS-C2) TO WS-NU
           MOVE FUNCTION NUMVAL-F(WS-C3) TO WS-X
           MOVE 0 TO WS-COL WS-HAVE
           EVALUATE FUNCTION TRIM(WS-NAME)
           WHEN "bessel_i_nu"
               MOVE 1 TO WS-COL
           WHEN "bessel_k_nu"
               MOVE 2 TO WS-COL
           WHEN "bessel_i_nu_scaled"
               MOVE 3 TO WS-COL
           WHEN "bessel_k_nu_scaled"
               MOVE 4 TO WS-COL
           WHEN OTHER
               DISPLAY "bessel_real: unknown function " FUNCTION TRIM(WS-NAME)
               ADD 1 TO WS-FAILS
               EXIT PARAGRAPH
           END-EVALUATE
           EVALUATE WS-COL
           WHEN 1
               IF WS-C4 NOT = "-" MOVE 1 TO WS-HAVE MOVE FUNCTION NUMVAL-F(WS-C4) TO WS-WANT END-IF
           WHEN 2
               IF WS-C5 NOT = "-" MOVE 1 TO WS-HAVE MOVE FUNCTION NUMVAL-F(WS-C5) TO WS-WANT END-IF
           WHEN 3
               IF WS-C6 NOT = "-" MOVE 1 TO WS-HAVE MOVE FUNCTION NUMVAL-F(WS-C6) TO WS-WANT END-IF
           WHEN 4
               IF WS-C7 NOT = "-" MOVE 1 TO WS-HAVE MOVE FUNCTION NUMVAL-F(WS-C7) TO WS-WANT END-IF
           END-EVALUATE
           IF WS-HAVE = 0
               EXIT PARAGRAPH
           END-IF
           MOVE 1.0E-13 TO WS-BOUND
           PERFORM CALL-SINGLE
           PERFORM COMPARE-ROW.

       REPLAY-JY.
           STRING FUNCTION TRIM(WS-DIR) "/bessel_real/jy.tsv"
               DELIMITED BY SIZE INTO WS-PATH
           PERFORM OPEN-FILE
           PERFORM UNTIL 1 = 0
               READ RES AT END EXIT PERFORM END-READ
               IF RES-LINE(1:1) NOT = "#" AND RES-LINE(1:8) NOT = "function"
                   PERFORM JY-ROW
               END-IF
           END-PERFORM
           CLOSE RES.

       JY-ROW.
           MOVE SPACES TO WS-NAME WS-C2 WS-C3 WS-C4 WS-C5
           UNSTRING RES-LINE DELIMITED BY WS-TAB INTO WS-NAME WS-C2 WS-C3
               WS-C4 WS-C5
           IF WS-NAME(1:12) = "bessel_jy_nu"
               EXIT PARAGRAPH
           END-IF
           MOVE FUNCTION NUMVAL-F(WS-C2) TO WS-NU
           MOVE FUNCTION NUMVAL-F(WS-C3) TO WS-X
           MOVE 0 TO WS-HAVE
           IF FUNCTION TRIM(WS-NAME) = "bessel_j_nu"
               MOVE 5 TO WS-COL
               IF WS-C4 NOT = "-" MOVE 1 TO WS-HAVE MOVE FUNCTION NUMVAL-F(WS-C4) TO WS-WANT END-IF
           ELSE
               MOVE 6 TO WS-COL
               IF WS-C5 NOT = "-" MOVE 1 TO WS-HAVE MOVE FUNCTION NUMVAL-F(WS-C5) TO WS-WANT END-IF
           END-IF
           PERFORM JY-BOUND
           PERFORM CALL-SINGLE
           IF WS-RC = 0
               IF WS-HAVE = 1
                   PERFORM COMPARE-ROW
               END-IF
           ELSE
               COMPUTE WS-KIND = FUNCTION MOD(WS-RC, 256)
               IF WS-KIND NOT = 1 AND WS-KIND NOT = 2
                   DISPLAY "bessel_real: bad status " WS-RC
                   ADD 1 TO WS-FAILS
               END-IF
               ADD 1 TO WS-REFUSED
           END-IF.

*> The tolerance of the Rust test: 1e-14 for a whole order, 1e-13 near x = order, else 2.2e-15.
       JY-BOUND.
           MOVE 2.2E-15 TO WS-BOUND
           COMPUTE WS-DIFF = FUNCTION ABS(WS-NU - FUNCTION INTEGER(WS-NU + 0.5))
           IF WS-DIFF < 1.0E-12
               MOVE 1.0E-14 TO WS-BOUND
           ELSE
               IF FUNCTION ABS(WS-NU) >= 1 AND WS-X >= 0.5 * FUNCTION ABS(WS-NU)
                   AND WS-X <= 2 * FUNCTION ABS(WS-NU)
                   MOVE 1.0E-13 TO WS-BOUND
               END-IF
           END-IF
*> NUMVAL-F reads the order and x with an error of about one ulp; the value changes with the
*> order at the rate |ln x| + ln(|nu| + 1) + 2 and with x at the rate |nu| + 1, so the bound
*> grows by that error.
           IF WS-X > 0
               COMPUTE WS-BOUND = WS-BOUND + 2.2E-16 * (FUNCTION ABS(WS-NU) + 1)
                   * (FUNCTION ABS(FUNCTION LOG(WS-X))
                   + FUNCTION LOG(FUNCTION ABS(WS-NU) + 1) + 2)
           END-IF.

*> In: WS-NAME, WS-NU, WS-X. Out: WS-R64 and WS-RC.
       CALL-SINGLE.
           MOVE 0 TO WS-R64 WS-RC
           INITIALIZE RM-DETAIL
           EVALUATE FUNCTION TRIM(WS-NAME)
           WHEN "bessel_j_nu"
               CALL "rm_special_bessel_j_nu" USING BY VALUE WS-NU BY VALUE WS-X
                   BY REFERENCE WS-R64 BY REFERENCE RM-DETAIL RETURNING WS-RC
           WHEN "bessel_y_nu"
               CALL "rm_special_bessel_y_nu" USING BY VALUE WS-NU BY VALUE WS-X
                   BY REFERENCE WS-R64 BY REFERENCE RM-DETAIL RETURNING WS-RC
           WHEN "bessel_i_nu"
               CALL "rm_special_bessel_i_nu" USING BY VALUE WS-NU BY VALUE WS-X
                   BY REFERENCE WS-R64 BY REFERENCE RM-DETAIL RETURNING WS-RC
           WHEN "bessel_k_nu"
               CALL "rm_special_bessel_k_nu" USING BY VALUE WS-NU BY VALUE WS-X
                   BY REFERENCE WS-R64 BY REFERENCE RM-DETAIL RETURNING WS-RC
           WHEN "bessel_i_nu_scaled"
               CALL "rm_special_bessel_i_nu_scaled" USING BY VALUE WS-NU BY VALUE WS-X
                   BY REFERENCE WS-R64 BY REFERENCE RM-DETAIL RETURNING WS-RC
           WHEN "bessel_k_nu_scaled"
               CALL "rm_special_bessel_k_nu_scaled" USING BY VALUE WS-NU BY VALUE WS-X
                   BY REFERENCE WS-R64 BY REFERENCE RM-DETAIL RETURNING WS-RC
           END-EVALUATE.

*> In: WS-R64, WS-RC, WS-WANT, WS-BOUND. The row passes at an absolute error of 1e-15 or a relative error within the bound.
       COMPARE-ROW.
           COMPUTE WS-DIFF = FUNCTION ABS(WS-R64 - WS-WANT)
           IF WS-WANT = 0
               MOVE WS-DIFF TO WS-ERR
           ELSE
               COMPUTE WS-ERR = WS-DIFF / FUNCTION ABS(WS-WANT)
           END-IF
           IF WS-RC NOT = 0 OR (WS-ERR > WS-BOUND AND WS-DIFF > 1.0E-15)
               DISPLAY "bessel_real: " FUNCTION TRIM(WS-NAME) " " WS-NU " " WS-X
                   " got " WS-R64 " expected " WS-WANT
               ADD 1 TO WS-FAILS
           ELSE
               ADD 1 TO WS-ANSWERED
           END-IF.

       REPLAY-ZEROS.
           STRING FUNCTION TRIM(WS-DIR) "/bessel_zeros/zeros.tsv"
               DELIMITED BY SIZE INTO WS-PATH
           PERFORM OPEN-FILE
           PERFORM UNTIL 1 = 0
               READ RES AT END EXIT PERFORM END-READ
               IF RES-LINE(1:1) NOT = "#" AND RES-LINE(1:8) NOT = "function"
                   PERFORM ZERO-ROW
               END-IF
           END-PERFORM
           CLOSE RES.

       ZERO-ROW.
           MOVE SPACES TO WS-NAME WS-C2 WS-C3 WS-C4
           UNSTRING RES-LINE DELIMITED BY WS-TAB INTO WS-NAME WS-C2 WS-C3 WS-C4
           MOVE FUNCTION NUMVAL(WS-C2) TO WS-ZN
           MOVE FUNCTION NUMVAL(WS-C3) TO WS-ZK
           MOVE FUNCTION NUMVAL-F(WS-C4) TO WS-WANT
           MOVE 0 TO WS-R64 WS-RC
           INITIALIZE RM-DETAIL
           EVALUATE FUNCTION TRIM(WS-NAME)
           WHEN "bessel_j_zero"
               CALL "rm_special_bessel_j_zero" USING BY VALUE WS-ZN BY VALUE WS-ZK
                   BY REFERENCE WS-R64 BY REFERENCE RM-DETAIL RETURNING WS-RC
           WHEN "bessel_y_zero"
               CALL "rm_special_bessel_y_zero" USING BY VALUE WS-ZN BY VALUE WS-ZK
                   BY REFERENCE WS-R64 BY REFERENCE RM-DETAIL RETURNING WS-RC
           WHEN "bessel_j_prime_zero"
               CALL "rm_special_bessel_j_prime_zero" USING BY VALUE WS-ZN BY VALUE WS-ZK
                   BY REFERENCE WS-R64 BY REFERENCE RM-DETAIL RETURNING WS-RC
           WHEN OTHER
               EXIT PARAGRAPH
           END-EVALUATE
           COMPUTE WS-ERR = FUNCTION ABS(WS-R64 - WS-WANT) / WS-WANT
           IF WS-RC NOT = 0 OR WS-ERR > 8.9E-16
               DISPLAY "bessel_real: " FUNCTION TRIM(WS-NAME) " " WS-ZN " " WS-ZK
                   " got " WS-R64 " expected " WS-WANT
               ADD 1 TO WS-FAILS
           ELSE
               ADD 1 TO WS-ZEROS
           END-IF.

*> Given a negative x, an order that has no value, and a zero order above 100, when the calls run,
*> then the kind is invalid_input, no_value and invalid_input.
       INVALID-INPUT.
           MOVE 0.5 TO WS-NU
           MOVE -1 TO WS-X
           INITIALIZE RM-DETAIL
           CALL "rm_special_bessel_j_nu" USING BY VALUE WS-NU BY VALUE WS-X
               BY REFERENCE WS-R64 BY REFERENCE RM-DETAIL RETURNING WS-RC
           COMPUTE WS-KIND = FUNCTION MOD(WS-RC, 256)
           IF WS-KIND NOT = RM-INVALID-INPUT
               DISPLAY "bessel_real: a negative x was accepted"
               ADD 1 TO WS-FAILS
           END-IF
           MOVE -0.5 TO WS-NU
           MOVE 0 TO WS-X
           CALL "rm_special_bessel_j_nu" USING BY VALUE WS-NU BY VALUE WS-X
               BY REFERENCE WS-R64 BY REFERENCE RM-DETAIL RETURNING WS-RC
           COMPUTE WS-KIND = FUNCTION MOD(WS-RC, 256)
           IF WS-KIND NOT = RM-NO-VALUE
               DISPLAY "bessel_real: J at x = 0 with order -1/2 gave kind " WS-KIND
               ADD 1 TO WS-FAILS
           END-IF
           MOVE 101 TO WS-ZN
           MOVE 1 TO WS-ZK
           CALL "rm_special_bessel_j_zero" USING BY VALUE WS-ZN BY VALUE WS-ZK
               BY REFERENCE WS-R64 BY REFERENCE RM-DETAIL RETURNING WS-RC
           COMPUTE WS-KIND = FUNCTION MOD(WS-RC, 256)
           IF WS-KIND NOT = RM-INVALID-INPUT
               DISPLAY "bessel_real: zero order 101 was accepted"
               ADD 1 TO WS-FAILS
           END-IF.

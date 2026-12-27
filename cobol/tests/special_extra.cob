*> Calls the Airy, Bessel and stable helper functions of the C library with CALL and compares
*> them with the reference files (read in place): airy.tsv, bessel.tsv and stable.dat. The three
*> paths are the arguments. A row of the Airy and Bessel files passes when
*> |y - o| <= k * eps * scale. A stable row passes within 4 eps of the value. An error row
*> passes when the status kind is the one that the row names.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SPECIALX.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT RES ASSIGN TO DYNAMIC WS-PATH
               ORGANIZATION LINE SEQUENTIAL FILE STATUS WS-FS.
       DATA DIVISION.
       FILE SECTION.
       FD RES.
       01 RES-LINE PIC X(600).
       WORKING-STORAGE SECTION.
       01 WS-PATH      PIC X(512).
       01 WS-FS        PIC XX.
       01 WS-TAB       PIC X VALUE X"09".
       01 WS-PASS      BINARY-LONG.
       01 WS-F1        PIC X(40).
       01 WS-F2        PIC X(120).
       01 WS-F3        PIC X(60).
       01 WS-F4        PIC X(60).
       01 WS-F5        PIC X(60).
       01 WS-F6        PIC X(60).
       01 WS-F7        PIC X(60).
       01 WS-F8        PIC X(60).
       01 WS-TOK       PIC X(60).
       01 WS-DEC       COMP-2.
       01 WS-ZTOK      PIC X(64).
       01 WS-FMT       PIC X(4) VALUE Z"%lf".
       01 WS-SC        BINARY-LONG.
       01 WS-A         COMP-2 OCCURS 3.
       01 WS-W         COMP-2 OCCURS 3.
       01 WS-SIGN      COMP-2.
       01 WS-NA        BINARY-LONG.
       01 WS-ARGS      PIC X(120).
       01 WS-ORD       BINARY-LONG.
       01 WS-LEN       BINARY-DOUBLE UNSIGNED.
       01 WS-OUT       COMP-2 OCCURS 130.
       01 WS-Y         COMP-2.
       01 WS-O         COMP-2.
       01 WS-SCALE     COMP-2.
       01 WS-K         COMP-2.
       01 WS-ERR       COMP-2.
       01 WS-BOUND     COMP-2.
       01 WS-EPS       COMP-2 VALUE 2.220446049250313E-16.
       01 WS-RC        BINARY-LONG.
       01 WS-KIND      BINARY-LONG.
       01 WS-WANT      BINARY-LONG.
       01 WS-ROWS      BINARY-LONG VALUE 0.
       01 WS-ERRROWS   BINARY-LONG VALUE 0.
       01 WS-FAILS     BINARY-LONG VALUE 0.
       01 WS-SKIP      BINARY-LONG.
       01 WS-HEAD      BINARY-LONG.
       01 WS-FUNC      PIC X(40).
       01 WS-IS-NAN    BINARY-LONG.
       01 WS-BUF-NAN.
          05 FILLER    PIC X(8) VALUE X"000000000000F87F".
       01 WS-NAN REDEFINES WS-BUF-NAN COMP-2.
       01 WS-BUF-INF.
          05 FILLER    PIC X(8) VALUE X"000000000000F07F".
       01 WS-INF REDEFINES WS-BUF-INF COMP-2.
       01 WS-BUF-NINF.
          05 FILLER    PIC X(8) VALUE X"000000000000F0FF".
       01 WS-NINF REDEFINES WS-BUF-NINF COMP-2.
       COPY RMSTATUS.
       COPY RMDETAIL.
       PROCEDURE DIVISION.
       MAIN.
           PERFORM VARYING WS-PASS FROM 1 BY 1 UNTIL WS-PASS > 3
               MOVE SPACES TO WS-PATH
               ACCEPT WS-PATH FROM ARGUMENT-VALUE
               IF WS-PATH = SPACES
                   DISPLAY "specialx: three file paths are needed"
                   MOVE 2 TO RETURN-CODE
                   STOP RUN
               END-IF
               PERFORM ONE-FILE
           END-PERFORM
           PERFORM BAD-INPUT
           DISPLAY "specialx: " WS-ROWS " rows, " WS-ERRROWS " error rows, "
               WS-FAILS " failures"
           IF WS-FAILS NOT = 0 OR WS-ROWS = 0
               DISPLAY "specialx: FAILED"
               MOVE 1 TO RETURN-CODE
           ELSE
               DISPLAY "specialx: ok"
           END-IF
           STOP RUN.

       ONE-FILE.
           OPEN INPUT RES
           IF WS-FS NOT = "00"
               DISPLAY "specialx: cannot open " FUNCTION TRIM(WS-PATH)
               MOVE 2 TO RETURN-CODE
               STOP RUN
           END-IF
           MOVE 0 TO WS-HEAD
           PERFORM UNTIL 1 = 0
               READ RES AT END EXIT PERFORM END-READ
               IF RES-LINE(1:1) NOT = "#"
                   IF WS-HEAD = 0
                       MOVE 1 TO WS-HEAD
                   ELSE
                       PERFORM ONE-ROW
                   END-IF
               END-IF
           END-PERFORM
           CLOSE RES.

       ONE-ROW.
           MOVE SPACES TO WS-F1 WS-F2 WS-F3 WS-F4 WS-F5 WS-F6 WS-F7 WS-F8
           MOVE 1 TO WS-SKIP
           MOVE 0 TO WS-ORD
           EVALUATE WS-PASS
           WHEN 1
      *> function x error o peer scale k
               UNSTRING RES-LINE DELIMITED BY WS-TAB INTO WS-F1 WS-F2 WS-F3
                   WS-F4 WS-F5 WS-F6 WS-F7
               MOVE WS-F2 TO WS-TOK
               PERFORM PARSE-TOKEN
               MOVE WS-DEC TO WS-A(1)
               MOVE WS-F7 TO WS-ARGS
           WHEN 2
      *> function n x error o peer scale k
               UNSTRING RES-LINE DELIMITED BY WS-TAB INTO WS-F1 WS-F8 WS-F2
                   WS-F3 WS-F4 WS-F5 WS-F6 WS-ARGS
               MOVE FUNCTION NUMVAL(WS-F8) TO WS-ORD
               MOVE WS-F2 TO WS-TOK
               PERFORM PARSE-TOKEN
               MOVE WS-DEC TO WS-A(1)
           WHEN 3
      *> function args expected
               UNSTRING RES-LINE DELIMITED BY WS-TAB INTO WS-F1 WS-F2 WS-F8
               MOVE SPACES TO WS-F3
               IF WS-F8(1:3) = "ERR"
                   MOVE "InvalidInput" TO WS-F3
               END-IF
               PERFORM SPLIT-ARGS
           END-EVALUATE
           MOVE FUNCTION TRIM(WS-F1) TO WS-FUNC
           PERFORM CALL-IT
           IF WS-SKIP = 0
               ADD 1 TO WS-ROWS
               PERFORM CHECK-ROW
           END-IF.

       SPLIT-ARGS.
           MOVE WS-F2 TO WS-ARGS
           MOVE SPACES TO WS-F4 WS-F5 WS-F6
           UNSTRING WS-ARGS DELIMITED BY "," INTO WS-F4 WS-F5 WS-F6
           MOVE WS-F4 TO WS-TOK
           PERFORM PARSE-TOKEN
           MOVE WS-DEC TO WS-A(1)
           MOVE WS-F5 TO WS-TOK
           PERFORM PARSE-TOKEN
           MOVE WS-DEC TO WS-A(2)
           MOVE WS-F6 TO WS-TOK
           PERFORM PARSE-TOKEN
           MOVE WS-DEC TO WS-A(3).

*> In: WS-TOK, a number in text, "nan", "inf" or "-inf". Out: WS-DEC.
       PARSE-TOKEN.
           MOVE 0 TO WS-DEC
           EVALUATE FUNCTION TRIM(WS-TOK)
           WHEN SPACES CONTINUE
           WHEN "nan" MOVE WS-NAN TO WS-DEC
           WHEN "inf" MOVE WS-INF TO WS-DEC
           WHEN "-inf" MOVE WS-NINF TO WS-DEC
           WHEN OTHER
      *> sscanf reads the decimal text to the nearest double (NUMVAL-F does not).
               MOVE SPACES TO WS-ZTOK
               STRING FUNCTION TRIM(WS-TOK) X"00" DELIMITED BY SIZE
                   INTO WS-ZTOK
               CALL "sscanf" USING BY REFERENCE WS-ZTOK
                   BY REFERENCE WS-FMT BY REFERENCE WS-DEC
                   RETURNING WS-SC
           END-EVALUATE.

*> Out: WS-RC, WS-Y. WS-SKIP = 0 when the function is one of the new ones.
       CALL-IT.
           MOVE 0 TO WS-SKIP WS-RC
           MOVE 0 TO WS-Y
           INITIALIZE RM-DETAIL
           EVALUATE WS-FUNC
           WHEN "airy_ai"
               CALL "rm_special_airy_ai" USING BY VALUE WS-A(1)
                   BY REFERENCE WS-Y BY REFERENCE RM-DETAIL RETURNING WS-RC
           WHEN "airy_aip"
               CALL "rm_special_airy_aip" USING BY VALUE WS-A(1)
                   BY REFERENCE WS-Y BY REFERENCE RM-DETAIL RETURNING WS-RC
           WHEN "airy_aie"
               CALL "rm_special_airy_aie" USING BY VALUE WS-A(1)
                   BY REFERENCE WS-Y BY REFERENCE RM-DETAIL RETURNING WS-RC
           WHEN "airy_aipe"
               CALL "rm_special_airy_aipe" USING BY VALUE WS-A(1)
                   BY REFERENCE WS-Y BY REFERENCE RM-DETAIL RETURNING WS-RC
           WHEN "airy_bi"
               CALL "rm_special_airy_bi" USING BY VALUE WS-A(1)
                   BY REFERENCE WS-Y BY REFERENCE RM-DETAIL RETURNING WS-RC
           WHEN "airy_bip"
               CALL "rm_special_airy_bip" USING BY VALUE WS-A(1)
                   BY REFERENCE WS-Y BY REFERENCE RM-DETAIL RETURNING WS-RC
           WHEN "airy_bie"
               CALL "rm_special_airy_bie" USING BY VALUE WS-A(1)
                   BY REFERENCE WS-Y BY REFERENCE RM-DETAIL RETURNING WS-RC
           WHEN "airy_bipe"
               CALL "rm_special_airy_bipe" USING BY VALUE WS-A(1)
                   BY REFERENCE WS-Y BY REFERENCE RM-DETAIL RETURNING WS-RC
           WHEN "airy"
               CALL "rm_special_airy" USING BY VALUE WS-A(1)
                   BY REFERENCE WS-OUT(1) BY REFERENCE RM-DETAIL RETURNING WS-RC
               MOVE WS-OUT(1) TO WS-Y
           WHEN "airy_scaled"
               CALL "rm_special_airy_scaled" USING BY VALUE WS-A(1)
                   BY REFERENCE WS-OUT(1) BY REFERENCE RM-DETAIL RETURNING WS-RC
               MOVE WS-OUT(1) TO WS-Y
           WHEN "airy_ai_zeros"
               MOVE WS-A(1) TO WS-LEN
               CALL "rm_special_airy_ai_zeros" USING BY REFERENCE WS-OUT(1)
                   BY VALUE WS-LEN BY REFERENCE RM-DETAIL RETURNING WS-RC
               MOVE WS-OUT(WS-LEN) TO WS-Y
           WHEN "airy_aip_zeros"
               MOVE WS-A(1) TO WS-LEN
               CALL "rm_special_airy_aip_zeros" USING BY REFERENCE WS-OUT(1)
                   BY VALUE WS-LEN BY REFERENCE RM-DETAIL RETURNING WS-RC
               MOVE WS-OUT(WS-LEN) TO WS-Y
           WHEN "airy_bi_zeros"
               MOVE WS-A(1) TO WS-LEN
               CALL "rm_special_airy_bi_zeros" USING BY REFERENCE WS-OUT(1)
                   BY VALUE WS-LEN BY REFERENCE RM-DETAIL RETURNING WS-RC
               MOVE WS-OUT(WS-LEN) TO WS-Y
           WHEN "airy_bip_zeros"
               MOVE WS-A(1) TO WS-LEN
               CALL "rm_special_airy_bip_zeros" USING BY REFERENCE WS-OUT(1)
                   BY VALUE WS-LEN BY REFERENCE RM-DETAIL RETURNING WS-RC
               MOVE WS-OUT(WS-LEN) TO WS-Y
           WHEN "bessel_j0"
               CALL "rm_special_bessel_j0" USING BY VALUE WS-A(1)
                   BY REFERENCE WS-Y BY REFERENCE RM-DETAIL RETURNING WS-RC
           WHEN "bessel_j1"
               CALL "rm_special_bessel_j1" USING BY VALUE WS-A(1)
                   BY REFERENCE WS-Y BY REFERENCE RM-DETAIL RETURNING WS-RC
           WHEN "bessel_y0"
               CALL "rm_special_bessel_y0" USING BY VALUE WS-A(1)
                   BY REFERENCE WS-Y BY REFERENCE RM-DETAIL RETURNING WS-RC
           WHEN "bessel_y1"
               CALL "rm_special_bessel_y1" USING BY VALUE WS-A(1)
                   BY REFERENCE WS-Y BY REFERENCE RM-DETAIL RETURNING WS-RC
           WHEN "bessel_i0"
               CALL "rm_special_bessel_i0" USING BY VALUE WS-A(1)
                   BY REFERENCE WS-Y BY REFERENCE RM-DETAIL RETURNING WS-RC
           WHEN "bessel_i1"
               CALL "rm_special_bessel_i1" USING BY VALUE WS-A(1)
                   BY REFERENCE WS-Y BY REFERENCE RM-DETAIL RETURNING WS-RC
           WHEN "bessel_i0e"
               CALL "rm_special_bessel_i0e" USING BY VALUE WS-A(1)
                   BY REFERENCE WS-Y BY REFERENCE RM-DETAIL RETURNING WS-RC
           WHEN "bessel_i1e"
               CALL "rm_special_bessel_i1e" USING BY VALUE WS-A(1)
                   BY REFERENCE WS-Y BY REFERENCE RM-DETAIL RETURNING WS-RC
           WHEN "bessel_k0"
               CALL "rm_special_bessel_k0" USING BY VALUE WS-A(1)
                   BY REFERENCE WS-Y BY REFERENCE RM-DETAIL RETURNING WS-RC
           WHEN "bessel_k1"
               CALL "rm_special_bessel_k1" USING BY VALUE WS-A(1)
                   BY REFERENCE WS-Y BY REFERENCE RM-DETAIL RETURNING WS-RC
           WHEN "bessel_k0e"
               CALL "rm_special_bessel_k0e" USING BY VALUE WS-A(1)
                   BY REFERENCE WS-Y BY REFERENCE RM-DETAIL RETURNING WS-RC
           WHEN "bessel_k1e"
               CALL "rm_special_bessel_k1e" USING BY VALUE WS-A(1)
                   BY REFERENCE WS-Y BY REFERENCE RM-DETAIL RETURNING WS-RC
           WHEN "bessel_j_fill"
               COMPUTE WS-LEN = WS-ORD + 1
               CALL "rm_special_bessel_j_fill" USING BY VALUE WS-A(1)
                   BY REFERENCE WS-OUT(1) BY VALUE WS-LEN
                   BY REFERENCE RM-DETAIL RETURNING WS-RC
               MOVE WS-OUT(WS-LEN) TO WS-Y
           WHEN "bessel_y_fill"
               COMPUTE WS-LEN = WS-ORD + 1
               CALL "rm_special_bessel_y_fill" USING BY VALUE WS-A(1)
                   BY REFERENCE WS-OUT(1) BY VALUE WS-LEN
                   BY REFERENCE RM-DETAIL RETURNING WS-RC
               MOVE WS-OUT(WS-LEN) TO WS-Y
           WHEN "bessel_i_fill"
               COMPUTE WS-LEN = WS-ORD + 1
               CALL "rm_special_bessel_i_fill" USING BY VALUE WS-A(1)
                   BY REFERENCE WS-OUT(1) BY VALUE WS-LEN
                   BY REFERENCE RM-DETAIL RETURNING WS-RC
               MOVE WS-OUT(WS-LEN) TO WS-Y
           WHEN "bessel_ie_fill"
               COMPUTE WS-LEN = WS-ORD + 1
               CALL "rm_special_bessel_ie_fill" USING BY VALUE WS-A(1)
                   BY REFERENCE WS-OUT(1) BY VALUE WS-LEN
                   BY REFERENCE RM-DETAIL RETURNING WS-RC
               MOVE WS-OUT(WS-LEN) TO WS-Y
           WHEN "bessel_k_fill"
               COMPUTE WS-LEN = WS-ORD + 1
               CALL "rm_special_bessel_k_fill" USING BY VALUE WS-A(1)
                   BY REFERENCE WS-OUT(1) BY VALUE WS-LEN
                   BY REFERENCE RM-DETAIL RETURNING WS-RC
               MOVE WS-OUT(WS-LEN) TO WS-Y
           WHEN "bessel_ke_fill"
               COMPUTE WS-LEN = WS-ORD + 1
               CALL "rm_special_bessel_ke_fill" USING BY VALUE WS-A(1)
                   BY REFERENCE WS-OUT(1) BY VALUE WS-LEN
                   BY REFERENCE RM-DETAIL RETURNING WS-RC
               MOVE WS-OUT(WS-LEN) TO WS-Y
           WHEN "cosm1"
               CALL "rm_special_cosm1" USING BY VALUE WS-A(1)
                   BY REFERENCE WS-Y BY REFERENCE RM-DETAIL RETURNING WS-RC
           WHEN "expit"
               CALL "rm_special_expit" USING BY VALUE WS-A(1)
                   BY REFERENCE WS-Y BY REFERENCE RM-DETAIL RETURNING WS-RC
           WHEN "exprel"
               CALL "rm_special_exprel" USING BY VALUE WS-A(1)
                   BY REFERENCE WS-Y BY REFERENCE RM-DETAIL RETURNING WS-RC
           WHEN "log1mexp"
               CALL "rm_special_log1mexp" USING BY VALUE WS-A(1)
                   BY REFERENCE WS-Y BY REFERENCE RM-DETAIL RETURNING WS-RC
           WHEN "log1pexp"
               CALL "rm_special_log1pexp" USING BY VALUE WS-A(1)
                   BY REFERENCE WS-Y BY REFERENCE RM-DETAIL RETURNING WS-RC
           WHEN "log1pmx"
               CALL "rm_special_log1pmx" USING BY VALUE WS-A(1)
                   BY REFERENCE WS-Y BY REFERENCE RM-DETAIL RETURNING WS-RC
           WHEN "log_expit"
               CALL "rm_special_log_expit" USING BY VALUE WS-A(1)
                   BY REFERENCE WS-Y BY REFERENCE RM-DETAIL RETURNING WS-RC
           WHEN "logit"
               CALL "rm_special_logit" USING BY VALUE WS-A(1)
                   BY REFERENCE WS-Y BY REFERENCE RM-DETAIL RETURNING WS-RC
           WHEN "logaddexp"
               CALL "rm_special_logaddexp" USING BY VALUE WS-A(1) BY VALUE WS-A(2)
                   BY REFERENCE WS-Y BY REFERENCE RM-DETAIL RETURNING WS-RC
           WHEN "hypot3"
               CALL "rm_special_hypot3" USING BY VALUE WS-A(1) BY VALUE WS-A(2)
                   BY VALUE WS-A(3)
                   BY REFERENCE WS-Y BY REFERENCE RM-DETAIL RETURNING WS-RC
           WHEN "sinc"
               CALL "rm_special_sinc" USING BY VALUE WS-A(1)
                   BY REFERENCE WS-Y BY REFERENCE RM-DETAIL RETURNING WS-RC
           WHEN "sinc_pi"
               CALL "rm_special_sinc_pi" USING BY VALUE WS-A(1)
                   BY REFERENCE WS-Y BY REFERENCE RM-DETAIL RETURNING WS-RC
           WHEN "sqrt1pm1"
               CALL "rm_special_sqrt1pm1" USING BY VALUE WS-A(1)
                   BY REFERENCE WS-Y BY REFERENCE RM-DETAIL RETURNING WS-RC
           WHEN "logsubexp"
               CALL "rm_special_logsubexp" USING BY VALUE WS-A(1) BY VALUE WS-A(2)
                   BY REFERENCE WS-Y BY REFERENCE RM-DETAIL RETURNING WS-RC
           WHEN "powm1"
               CALL "rm_special_powm1" USING BY VALUE WS-A(1) BY VALUE WS-A(2)
                   BY REFERENCE WS-Y BY REFERENCE RM-DETAIL RETURNING WS-RC
           WHEN "rel_entr"
               CALL "rm_special_rel_entr" USING BY VALUE WS-A(1) BY VALUE WS-A(2)
                   BY REFERENCE WS-Y BY REFERENCE RM-DETAIL RETURNING WS-RC
           WHEN "xlog1py"
               CALL "rm_special_xlog1py" USING BY VALUE WS-A(1) BY VALUE WS-A(2)
                   BY REFERENCE WS-Y BY REFERENCE RM-DETAIL RETURNING WS-RC
           WHEN "xlogy"
               CALL "rm_special_xlogy" USING BY VALUE WS-A(1) BY VALUE WS-A(2)
                   BY REFERENCE WS-Y BY REFERENCE RM-DETAIL RETURNING WS-RC
           WHEN "logsumexp"
               MOVE 3 TO WS-LEN
               CALL "rm_special_logsumexp" USING BY REFERENCE WS-A(1)
                   BY VALUE WS-LEN BY REFERENCE WS-Y
                   BY REFERENCE RM-DETAIL RETURNING WS-RC
           WHEN "spherical_bessel_j"
               CALL "rm_special_spherical_bessel_j" USING BY VALUE WS-ORD
                   BY VALUE WS-A(1)
                   BY REFERENCE WS-Y BY REFERENCE RM-DETAIL RETURNING WS-RC
           WHEN "spherical_bessel_y"
               CALL "rm_special_spherical_bessel_y" USING BY VALUE WS-ORD
                   BY VALUE WS-A(1)
                   BY REFERENCE WS-Y BY REFERENCE RM-DETAIL RETURNING WS-RC
           WHEN OTHER
               MOVE 1 TO WS-SKIP
           END-EVALUATE.

       CHECK-ROW.
           IF WS-PASS < 3 AND WS-F3 NOT = "-"
               PERFORM CHECK-ERROR-ROW
           ELSE
               IF WS-PASS = 3 AND WS-F3 NOT = SPACES
                   PERFORM CHECK-ERROR-ROW
               ELSE
                   PERFORM CHECK-VALUE-ROW
               END-IF
           END-IF.

       CHECK-ERROR-ROW.
           ADD 1 TO WS-ERRROWS
           COMPUTE WS-KIND = FUNCTION MOD(WS-RC, 256)
           MOVE 1 TO WS-WANT
           IF WS-F3(1:7) = "NoValue" MOVE 2 TO WS-WANT END-IF
           IF WS-RC = 0 OR WS-KIND NOT = WS-WANT
               DISPLAY "specialx: " FUNCTION TRIM(WS-FUNC) " " FUNCTION TRIM(WS-F2)
                   " status " WS-RC " expected kind " WS-WANT
               ADD 1 TO WS-FAILS
           END-IF.

       CHECK-VALUE-ROW.
           IF WS-RC NOT = 0
               DISPLAY "specialx: " FUNCTION TRIM(WS-FUNC) " " FUNCTION TRIM(WS-F2)
                   " status " WS-RC " expected 0"
               ADD 1 TO WS-FAILS
           ELSE
               IF WS-PASS < 3
                   MOVE WS-F4 TO WS-TOK
               ELSE
                   MOVE WS-F8 TO WS-TOK
               END-IF
               PERFORM PARSE-TOKEN
               MOVE WS-DEC TO WS-O
               IF WS-PASS < 3
                   MOVE WS-F6 TO WS-TOK
                   PERFORM PARSE-TOKEN
                   MOVE WS-DEC TO WS-SCALE
                   MOVE WS-ARGS TO WS-TOK
                   PERFORM PARSE-TOKEN
                   MOVE WS-DEC TO WS-K
                   COMPUTE WS-BOUND = WS-K * WS-EPS * WS-SCALE
               ELSE
                   COMPUTE WS-BOUND = 4 * WS-EPS * FUNCTION ABS(WS-O)
               END-IF
               PERFORM COMPARE
           END-IF.

       COMPARE.
           IF WS-O = WS-INF OR WS-O = WS-NINF
               IF WS-Y NOT = WS-O
                   PERFORM REPORT-FAIL
               END-IF
           ELSE
               COMPUTE WS-ERR = FUNCTION ABS(WS-Y - WS-O)
               IF WS-Y NOT = WS-O AND WS-ERR > WS-BOUND
                   PERFORM REPORT-FAIL
               END-IF
           END-IF.

       REPORT-FAIL.
           DISPLAY "specialx: " FUNCTION TRIM(WS-FUNC) " " FUNCTION TRIM(WS-F2)
               " got " WS-Y " expected " WS-O
           ADD 1 TO WS-FAILS.

       BAD-INPUT.
           MOVE WS-NAN TO WS-A(1)
           INITIALIZE RM-DETAIL
           CALL "rm_special_bessel_j0" USING BY VALUE WS-A(1)
               BY REFERENCE WS-Y BY REFERENCE RM-DETAIL RETURNING WS-RC
           IF WS-RC = 0
               DISPLAY "specialx: bessel_j0 accepted NaN"
               ADD 1 TO WS-FAILS
           END-IF
           PERFORM WEIGHTED-CHECK.

*> logsumexp_weighted has no reference rows: x = (0, 0) with weights (1, 1) gives ln 2 and sign 1; a NaN x is an invalid input.
       WEIGHTED-CHECK.
           MOVE 0 TO WS-A(1) WS-A(2)
           MOVE 1 TO WS-W(1) WS-W(2)
           MOVE 2 TO WS-LEN
           INITIALIZE RM-DETAIL
           CALL "rm_special_logsumexp_weighted" USING BY REFERENCE WS-A(1)
               BY REFERENCE WS-W(1) BY VALUE WS-LEN BY REFERENCE WS-Y
               BY REFERENCE WS-SIGN BY REFERENCE RM-DETAIL RETURNING WS-RC
           COMPUTE WS-ERR = FUNCTION ABS(WS-Y - FUNCTION LOG(2))
           IF WS-RC NOT = 0 OR WS-ERR > 0.000000000001 OR WS-SIGN NOT = 1
               DISPLAY "specialx: logsumexp_weighted sum status " WS-RC
               ADD 1 TO WS-FAILS
           END-IF
           MOVE WS-NAN TO WS-A(1)
           INITIALIZE RM-DETAIL
           CALL "rm_special_logsumexp_weighted" USING BY REFERENCE WS-A(1)
               BY REFERENCE WS-W(1) BY VALUE WS-LEN BY REFERENCE WS-Y
               BY REFERENCE WS-SIGN BY REFERENCE RM-DETAIL RETURNING WS-RC
           IF WS-RC = 0
               DISPLAY "specialx: logsumexp_weighted accepted NaN"
               ADD 1 TO WS-FAILS
           END-IF.

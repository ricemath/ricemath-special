      *> Given generated reference data, replay character calls and bulk
      *> results, then compare summaries merged through both C entry points.
       identification division.
       program-id. metadata-bulk.
       environment division.
       input-output section.
       file-control.
           select ref-file assign to ws-path
               organization line sequential file status ws-fs.
       data division.
       file section.
       fd ref-file.
       01 ref-line pic x(600).
       working-storage section.
       01 ws-path pic x(512).
       01 ws-dir pic x(400).
       01 ws-fs pic xx.
       01 ws-tab pic x value x"09".
       01 ws-field.
          05 ws-f pic x(80) occurs 7.
       01 ws-q binary-long unsigned.
       01 ws-n binary-long unsigned.
       01 ws-m binary-long unsigned.
       01 ws-props.
          05 ws-prop binary-long unsigned occurs 4.
       01 ws-complex.
          05 ws-part comp-2 occurs 2.
       01 ws-want comp-2.
       01 ws-rc binary-long.
       01 ws-kind binary-long.
       01 ws-id binary-long.
       01 ws-arity binary-long.
       01 ws-count binary-long.
       01 ws-i binary-long.
       01 ws-j binary-long.
       01 ws-rows binary-long value 0.
       01 ws-chars binary-long value 0.
       01 ws-fails binary-long value 0.
       01 ws-name pic x(80).
       01 ws-x comp-2.
       01 ws-y comp-2.
       01 ws-status binary-long.
       01 ws-two binary-double unsigned value 2.
       01 ws-pair-inputs.
          05 ws-pair-x comp-2 occurs 2.
       01 ws-pair-outputs.
          05 ws-pair-y comp-2 occurs 2.
       01 ws-pair-statuses.
          05 ws-pair-status binary-long occurs 2.
       01 ws-pair-wants.
          05 ws-pair-want comp-2 occurs 2.
       01 ws-pair-bounds.
          05 ws-pair-bound comp-2 occurs 2.
       01 ws-null usage pointer value null.
       01 ws-inputs.
          05 ws-input usage pointer.
       01 ws-outputs.
          05 ws-output usage pointer.
       01 cast-size binary-double unsigned value 80.
       01 ws-one binary-double unsigned value 1.
       01 ws-zero binary-double unsigned value 0.
       01 ws-row binary-double unsigned.
       copy RMDETAIL.
       copy RMSUMMARY replacing ==RM-SUMMARY== by ==WS-ALL==.
       copy RMSUMMARY replacing ==RM-SUMMARY== by ==WS-LEFT==.
       copy RMSUMMARY replacing ==RM-SUMMARY== by ==WS-RIGHT==.
       copy RMSUMMARY replacing ==RM-SUMMARY== by ==WS-BULK-SUM==.
       copy RMVALUES replacing ==RM-VALUES== by ==WS-VALUES==.
       copy RMVALUES replacing ==RM-VALUES== by ==WS-MERGED==.
       copy RMBULK replacing ==RM-BULK== by ==WS-STATS==.
       copy RMBULK replacing ==RM-BULK== by ==WS-OTHER==.
       procedure division.
       main.
           accept ws-dir from argument-value
           if ws-dir = spaces move "tests/data" to ws-dir end-if
           perform registry-checks
           display "registry-checks: " ws-fails
           perform character-replay
           display "character-replay: " ws-fails
           perform bulk-replay
           display "bulk-replay: " ws-fails
           perform invalid-checks
           display "invalid-checks: " ws-fails
           if ws-fails not = 0 or ws-chars = 0 or ws-rows = 0
               display "metadata_bulk: FAILED " ws-fails
                   " characters=" ws-chars " rows=" ws-rows
               move 1 to return-code
           else
               display "metadata_bulk: ok characters=" ws-chars
                   " bulk rows=" ws-rows
           end-if
           stop run.
       check-ok.
           if ws-rc not = 0
               display "unexpected status " ws-rc
               add 1 to ws-fails
           end-if.
       open-reference.
           open input ref-file
           if ws-fs not = "00"
               display "cannot open " function trim(ws-path)
               move 1 to return-code
               stop run
           end-if.
       registry-checks.
           call "rm_special_function_count" returning ws-count
           if ws-count < 1 add 1 to ws-fails end-if
           perform varying ws-i from 0 by 1 until ws-i >= ws-count
               move all "!" to ws-name
               call "rm_special_function_name" using by value ws-i
                   by reference ws-name by value
                   cast-size returning ws-rc
               perform check-ok
               call "rm_special_function_id" using by reference ws-name
                   ws-id returning ws-rc
               perform check-ok
               if ws-id not = ws-i add 1 to ws-fails end-if
               call "rm_special_function_arity" using by value ws-id
                   returning ws-arity
               if ws-arity < 1 or ws-arity > 4
                   add 1 to ws-fails
               end-if
           end-perform.
       character-replay.
           move spaces to ws-path
           string function trim(ws-dir)
               "/zeta_complex/dirichlet_characters.tsv"
               into ws-path end-string
           perform open-reference
           perform forever
               read ref-file at end exit perform end-read
               if ref-line(1:10) = "dirichlet_"
                   move spaces to ws-field
                   unstring ref-line delimited by ws-tab into
                       ws-f(1) ws-f(2) ws-f(3) ws-f(4) ws-f(5)
                       ws-f(6) ws-f(7) end-unstring
                   compute ws-q = function numval-f(ws-f(2))
                   compute ws-n = function numval-f(ws-f(3))
                   if ws-f(1) = "dirichlet_value"
                       compute ws-m = function numval-f(ws-f(4))
                       call "rm_special_dirichlet_character_value"
                           using by value ws-q ws-n ws-m
                           by reference ws-complex RM-DETAIL
                           returning ws-rc
                       perform check-ok
                       perform varying ws-j from 1 by 1 until ws-j > 2
                           compute ws-want =
                               function numval-f(ws-f(ws-j + 5))
                           if function abs(ws-part(ws-j) - ws-want)
                               > 1.0e-12
                               add 1 to ws-fails
                           end-if
                       end-perform
                   else
                       call "rm_special_dirichlet_character_info"
                           using by value ws-q ws-n
                           by reference ws-props RM-DETAIL
                           returning ws-rc
                       perform check-ok
                       perform varying ws-j from 1 by 1 until ws-j > 4
                           evaluate ws-j
                               when 1 move ws-f(7) to ws-f(1)
                               when 2 move ws-f(6) to ws-f(1)
                               when 3 move ws-f(4) to ws-f(1)
                               when 4 move ws-f(5) to ws-f(1)
                           end-evaluate
                           compute ws-want = function numval-f(ws-f(1))
                           if ws-prop(ws-j) not = ws-want
                               add 1 to ws-fails
                           end-if
                       end-perform
                   end-if
                   add 1 to ws-chars
               end-if
           end-perform
           close ref-file.
       bulk-replay.
           call "rm_special_summary_init" using by reference ws-all
               by value ws-one returning ws-rc
           perform check-ok
           call "rm_special_summary_init" using by reference ws-left
               by value ws-one returning ws-rc
           perform check-ok
           call "rm_special_summary_init" using by reference ws-right
               by value ws-one returning ws-rc
           perform check-ok
           initialize ws-stats ws-other
           move function length(ws-stats) to RM-SIZE of ws-stats
           move function length(ws-other) to RM-SIZE of ws-other
           set RM-SUMMARY-PTR of ws-stats to address of ws-all
           set ws-input to address of ws-x
           set ws-output to address of ws-y
           move z"normal_cdf" to ws-name
           call "rm_special_function_id" using by reference ws-name
               ws-id returning ws-rc
           perform check-ok
           move spaces to ws-path
           string function trim(ws-dir) "/erfi_normal.tsv"
               into ws-path end-string
           perform open-reference
           perform forever
               read ref-file at end exit perform end-read
               if ref-line(1:11) = "normal_cdf" & x"09"
                   move spaces to ws-field
                   unstring ref-line delimited by ws-tab into
                       ws-f(1) ws-f(2) ws-f(3) ws-f(4)
                       ws-f(5) ws-f(6) ws-f(7) end-unstring
                   if ws-f(3) = "-"
                   compute ws-x = function numval-f(ws-f(2))
                   compute ws-want = function numval-f(ws-f(4))
                   call "rm_special_call_batch" using by value ws-id
                       ws-one ws-one by reference ws-inputs
                       by value ws-one by reference ws-outputs ws-status
                       returning ws-rc
                   perform check-ok
                   if ws-status not = 0 or
                       function abs(ws-y - ws-want) >
                       function numval-f(ws-f(7)) * 2.220446049250313e-16
                       * function numval-f(ws-f(6))
                       display "batch mismatch " ws-x " got " ws-y
                           " expected " ws-want
                       add 1 to ws-fails
                   end-if
                   if ws-rows < 2
                       compute ws-j = ws-rows + 1
                       move ws-x to ws-pair-x(ws-j)
                       move ws-want to ws-pair-want(ws-j)
                       compute ws-pair-bound(ws-j) =
                           function numval-f(ws-f(7)) *
                           2.220446049250313e-16 *
                           function numval-f(ws-f(6))
                   end-if
                   move ws-rows to ws-row
                   call "rm_special_call_batch_stats" using
                       by value ws-id ws-one ws-row ws-one
                       by reference ws-inputs ws-y ws-status ws-stats
                       returning ws-rc
                   perform check-ok
                   if function mod(ws-rows, 2) = 0
                       set RM-SUMMARY-PTR of ws-other
                           to address of ws-left
                   else
                       set RM-SUMMARY-PTR of ws-other
                           to address of ws-right
                   end-if
                   call "rm_special_call_batch_stats" using
                       by value ws-id ws-one ws-row ws-one
                       by reference ws-inputs ws-y ws-status ws-other
                       returning ws-rc
                   perform check-ok
                   add 1 to ws-rows
                   end-if
               end-if
           end-perform
           close ref-file
           set ws-input to address of ws-pair-inputs
           set ws-output to address of ws-pair-outputs
           call "rm_special_call_batch" using by value ws-id
               ws-two ws-one by reference ws-inputs
               by value ws-one by reference ws-outputs ws-pair-statuses
               returning ws-rc
           perform check-ok
           perform varying ws-j from 1 by 1 until ws-j > 2
               if ws-pair-status(ws-j) not = 0 or
                   function abs(ws-pair-y(ws-j) - ws-pair-want(ws-j))
                       > ws-pair-bound(ws-j)
                   display "multiple row batch mismatch " ws-j
                   add 1 to ws-fails
               end-if
           end-perform
           call "rm_special_summary_values_get" using
               by reference ws-all ws-values returning ws-rc
           perform check-ok
      *> Preserve the left chunk through the public summary operation.
           call "rm_special_summary_init" using by reference ws-bulk-sum
               by value ws-one returning ws-rc
           perform check-ok
           call "rm_special_summary_merge" using
               by reference ws-bulk-sum ws-left returning ws-rc
           perform check-ok
           set RM-SUMMARY-PTR of ws-stats to address of ws-bulk-sum
           set RM-SUMMARY-PTR of ws-other to address of ws-right
           call "rm_special_bulk_stats_merge" using
               by reference ws-stats ws-other returning ws-rc
           perform check-ok
           call "rm_special_summary_values_get" using
               by reference ws-bulk-sum ws-merged returning ws-rc
           perform check-ok
           perform compare-values
           call "rm_special_summary_merge" using
               by reference ws-left ws-right returning ws-rc
           perform check-ok
           call "rm_special_summary_values_get" using
               by reference ws-left ws-merged returning ws-rc
           perform check-ok
           perform compare-values.
       compare-values.
           if RM-COUNT of ws-merged not = ws-rows or
               RM-FAILED of ws-merged not = 0 or
               RM-MIN-ROW of ws-merged not = RM-MIN-ROW of ws-values or
               RM-MAX-ROW of ws-merged not = RM-MAX-ROW of ws-values
               add 1 to ws-fails
           end-if
           if function abs(RM-MEAN of ws-merged - RM-MEAN of ws-values)
               > 1.0e-12 * function max(1, RM-MEAN of ws-values) or
               function abs(RM-STD-DEV of ws-merged -
                   RM-STD-DEV of ws-values) >
                   1.0e-12 * function max(1, RM-STD-DEV of ws-values) or
               RM-MIN of ws-merged not = RM-MIN of ws-values or
               RM-MAX of ws-merged not = RM-MAX of ws-values
               add 1 to ws-fails
           end-if.
       invalid-checks.
           set ws-input to address of ws-left
           call "rm_special_summary_merge" using
               by reference ws-left by value ws-input returning ws-rc
           set ws-input to address of ws-pair-inputs
           if ws-rc not = 1 add 1 to ws-fails end-if
           move 0 to RM-SIZE of ws-other
           call "rm_special_bulk_stats_merge" using
               by reference ws-stats ws-other returning ws-rc
           if ws-rc not = 1 add 1 to ws-fails end-if
           call "rm_special_call_batch" using by value ws-id
               ws-one ws-zero by reference ws-inputs
               by value ws-one by reference ws-outputs ws-status
               returning ws-rc
           if ws-rc not = 1 add 1 to ws-fails end-if
           move -1 to ws-id
           call "rm_special_function_arity" using by value ws-id
               returning ws-arity
           if ws-arity not = -1 add 1 to ws-fails end-if
           move all "!" to ws-name
           call "rm_special_function_name" using by value ws-id
               by reference ws-name by value ws-one returning ws-rc
           if ws-rc not = 1 or ws-name not = all "!"
               add 1 to ws-fails
           end-if
           move z"unknown-function" to ws-name
           move -1 to ws-id
           call "rm_special_function_id" using by reference ws-name
               ws-id returning ws-rc
           if ws-rc not = 1 or ws-id not = -1
               add 1 to ws-fails
           end-if
           call "rm_special_call_batch" using by value ws-id
               ws-one ws-one by reference ws-inputs
               by value ws-one by reference ws-outputs ws-status
               returning ws-rc
           if ws-rc not = 1 add 1 to ws-fails end-if
           move 0 to ws-q ws-n ws-m
           call "rm_special_dirichlet_character_value" using
               by value ws-q ws-n ws-m
               by reference ws-complex RM-DETAIL returning ws-rc
           call "rm_special_error_kind" using by value ws-rc
               returning ws-kind
           if ws-kind not = 1 add 1 to ws-fails end-if
           call "rm_special_dirichlet_character_info" using
               by value ws-q ws-n by reference ws-props RM-DETAIL
               returning ws-rc
           call "rm_special_error_kind" using by value ws-rc
               returning ws-kind
           if ws-kind not = 1 add 1 to ws-fails end-if
           call "rm_special_summary_values_get" using
               by value ws-null by reference ws-values returning ws-rc
           if ws-rc not = 4 add 1 to ws-fails end-if
           call "rm_special_summary_merge" using
               by value ws-null by reference ws-left returning ws-rc
           if ws-rc not = 4 add 1 to ws-fails end-if
           call "rm_special_summary_init" using by value ws-null ws-one
               returning ws-rc
           if ws-rc not = 4 add 1 to ws-fails end-if
           call "rm_special_bulk_stats_merge" using
               by value ws-null by reference ws-other returning ws-rc
           if ws-rc not = 4 add 1 to ws-fails end-if.

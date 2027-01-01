      *> rm_special_bulk_stats for a 64-bit C ABI (size_t is 8 bytes).
      *> Initialize the record, set RM-SIZE to FUNCTION LENGTH(RM-BULK),
      *> and set unused pointer fields explicitly to NULL.
       01 RM-BULK.
          05 RM-SIZE binary-double unsigned.
          05 RM-SUMMARY-PTR usage pointer.
          05 RM-N-LIMITS binary-double unsigned.
          05 RM-LIMITS-PTR usage pointer.
          05 RM-N-BINS binary-double unsigned.
          05 RM-HIST-LOW comp-2.
          05 RM-HIST-HIGH comp-2.
          05 RM-BIN-COUNTS usage pointer.
          05 RM-HIST-BELOW binary-double unsigned.
          05 RM-HIST-ABOVE binary-double unsigned.
          05 RM-N-GROUPS binary-double unsigned.
          05 RM-GROUPS-PTR usage pointer.
          05 RM-N-GROUP-IDS binary-double unsigned.
          05 RM-GROUP-IDS usage pointer.

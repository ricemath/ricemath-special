# Bulk calls with statistics

## call_batch_stats

Calls one function of the table for a column of rows and keeps a summary of the results (count, mean and variance of the good rows) next to the optional output and row status. Each row has the bits of the plain call.

The summary uses a running mean and variance update for each value (Welford), and one merge of two summaries when parts run on separate threads (Chan, Golub and LeVeque). Range and errors: an error in the call is returned before any value is written; a bad row gives a status that is not 0. Derivation: the update of the mean m and the sum of squares S for a new value x is d = x - m, m' = m + d/n, S' = S + d (x - m'); the merge of two parts adds the counts and sums and corrects S by the square of the difference of the means times n_a n_b / (n_a + n_b). The two papers are named in the register as the usual origin; their text was not read.

## call_batch_stats_f32

Same method as call_batch_stats, for f32 columns. The summary is kept in f64. Derivation: as call_batch_stats.

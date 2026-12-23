Plan: add generic n-input helper in src/uncertain.rs, then _u/_propagate for beta, ln_beta, gamma_ratio family first (analytic grads via digamma). Then incomplete_beta etc. as time allows; commit often.
beta + gamma_ratio family done, tests/uncertain_u2.rs passes; remaining: incomplete_beta, beta_inc_inv, expint, oracle tsv, go pendingGo, docs, gate
added specs, oracle two-input rows, tests/uncertain_u3.rs replay (passes); next: gate failures (go pendingGo, check_pages), then stop

Plan: add generic n-input helper in src/uncertain.rs, then _u/_propagate for beta, ln_beta, gamma_ratio family first (analytic grads via digamma). Then incomplete_beta etc. as time allows; commit often.
beta + gamma_ratio family done, tests/uncertain_u2.rs passes; remaining: incomplete_beta, beta_inc_inv, expint, oracle tsv, go pendingGo, docs, gate

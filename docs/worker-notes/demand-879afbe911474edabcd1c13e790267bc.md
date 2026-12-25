Run note: the post-check found lint and bloat errors in tools/lint/fix_dist_docs_once.py, a one-off script that nothing references.
I removed it with `git rm`. The Usage and See also sections it added are already in src/distributions.rs.
I did not run the whole gate.

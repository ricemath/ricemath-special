# In plain words, part 1

The website shows each text on the page of its function. The formulas, units and limits are in
[functions.md](../functions.md).

### status_code

**In plain words:** Tells you which kind of problem stopped a calculation, using a number. Use it when sorting failed rows of a table by the reason they failed.

### function_info

**In plain words:** Gives the name of a calculation and the names of the values it needs and produces. Use it when building a menu of calculations or labeling columns in a table.

### function_id

**In plain words:** Finds the number that selects a calculation from its name. Use it before applying a named calculation to rows in a table.

### call_batch

**In plain words:** Gives a calculation result and a success or failure code for each row of a table. Use it to process many rows together while letting good rows finish even if another row fails.

### call_batch_f32

**In plain words:** Gives results and success or failure codes for table rows using numbers that take less storage but keep fewer digits. Use it when processing a table stored in this smaller number format.

### beta_inc_c

**In plain words:** Gives the chance of being above a chosen point on a curve for values bounded at both ends. Use it when a calculation needs a very small chance above the cutoff without losing it by subtraction.

### f_cdf

**In plain words:** Gives the chance that a ratio of two estimates of spread is at or below a chosen value. Use it when comparing how widely measurements vary in two groups.

### f_sf

**In plain words:** Gives the chance that a ratio of two estimates of spread exceeds a chosen value. Use it when comparing groups and the chance of such a large ratio is small.

### binomial_cdf

**In plain words:** Gives the chance of no more than a chosen count of successes in repeated independent attempts with the same chance of success. Use it when checking counts of passes in repeated trials.

### expint_en

**In plain words:** Gives an accumulated total of contributions that fade exponentially and are further reduced by a chosen whole power of position along the range. Use it when a calculation adds fading contributions over an unbounded range.

### polygamma

**In plain words:** Gives successive rates of change of the curve that describes how fast the logarithm of the extended factorial changes. Use it when a calculation needs the slope or further changes of that curve.

### hurwitz_zeta

**In plain words:** Gives the total of shrinking contributions from evenly spaced positive values, with a starting point you choose. Use it when a calculation needs a power sum that starts between whole numbers.

### zeta

**In plain words:** Gives the total of inverse powers of successive positive whole numbers where that sum settles, and extends it beyond that range. Use it when a calculation involves a long power sum.

### zetac

**In plain words:** Gives the part of the whole-number power sum left after its first contribution is removed. Use it when that remaining total is so small that subtracting from the full sum would lose digits.

### dilog

**In plain words:** Gives the accumulated area of a curve built from a logarithm divided by its distance from the origin. Use it when a calculation calls for this total rather than the height of the curve at a point.

### dirichlet_eta

**In plain words:** Gives a power sum whose successive contributions alternate between adding and subtracting, and extends it beyond where the sum settles. Use it when a calculation involves a long sequence of alternating contributions.

### logsumexp_weighted

**In plain words:** Gives the logarithm of the size of a weighted total of exponentials, together with its sign. Use it when combining contributions that can add or cancel and would be too large to add directly.

### struve_h0

**In plain words:** Gives a curve that rises and falls, with opposite values at opposite distances from the origin. Use it when a calculation needs the ordinary sign-changing curve of this family.

### struve_h1

**In plain words:** Gives the companion ordinary curve with matching values at opposite distances from the origin. Use it when a calculation needs the form that stays the same when the input changes sign.

### struve_l0

**In plain words:** Gives a rapidly growing curve with opposite values at opposite distances from the origin. Use it when a calculation needs the growing, sign-changing form rather than the ordinary curve that rises and falls.

### struve_l1

**In plain words:** Gives the companion growing curve with matching values at opposite distances from the origin. Use it when a calculation needs the growing form that stays the same when the input changes sign.

function [y, err] = neg_binomial_cdf(k, r, p)
%NEG_BINOMIAL_CDF Special function neg_binomial_cdf (group: distribution functions), element by element.
%   Y = ricemath.special.neg_binomial_cdf(k, r, p) calls the ricemath special C library.
%
%   Inputs (real arrays, dimensionless; scalars broadcast, other sizes must agree):
%     k  real numeric array
%     r  real numeric array
%     p  real numeric array
%
%   Outputs:
%     y  array of the input shape; double, or single when any input is single.
%     err  empty on success; C status and detail on failure (y is empty).
%
%   Errors:
%     ricemath:special:<kind name>  with the error detail text of the C library
%     (invalid_input, no_value, no_convergence, null_pointer, panic, unknown_error).
%
% Copyright (c) 2026 Kevin J. Rice

    [y, err] = ricemath_special_call('neg_binomial_cdf', nargout, k, r, p);
end

function y = binomial_cdf(k, n, p)
%BINOMIAL_CDF Special function binomial_cdf (group: inverse incomplete beta), element by element.
%   Y = ricemath.special.binomial_cdf(k, n, p) calls the ricemath special C library.
%
%   Inputs (real arrays, dimensionless; scalars broadcast, other sizes must agree):
%     k  real numeric array
%     n  real numeric array
%     p  real numeric array
%
%   Outputs:
%     y  array of the input shape; double, or single when any input is single.
%
%   Errors:
%     ricemath:special:<kind name>  with the error detail text of the C library
%     (invalid_input, no_value, no_convergence, null_pointer, panic, unknown_error).
%
% Copyright (c) 2026 Kevin J. Rice

    y = ricemath_special_call('binomial_cdf', k, n, p);
end

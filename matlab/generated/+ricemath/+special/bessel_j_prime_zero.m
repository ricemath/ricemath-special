function [y, err] = bessel_j_prime_zero(n, k)
%BESSEL_J_PRIME_ZERO Special function bessel_j_prime_zero (group: zeros of J_n, Y_n and J_n' (n <= 100, 1 <= k <= 1000, else not supported)), element by element.
%   Y = ricemath.special.bessel_j_prime_zero(n, k) calls the ricemath special C library.
%
%   Inputs (real arrays, dimensionless; scalars broadcast, other sizes must agree):
%     n  real numeric array; integer-valued, 0 to 4294967295
%     k  real numeric array; integer-valued, 0 to 4294967295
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

    [y, err] = ricemath_special_call('bessel_j_prime_zero', nargout, n, k);
end

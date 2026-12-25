function [y, err] = lambert_wm1_prime_branch(p)
%LAMBERT_WM1_PRIME_BRANCH Special function lambert_wm1_prime_branch (group: out points to four values: Ai, Ai', Bi, Bi'), element by element.
%   Y = ricemath.special.lambert_wm1_prime_branch(p) calls the ricemath special C library.
%
%   Inputs (real arrays, dimensionless; scalars broadcast, other sizes must agree):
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

    [y, err] = ricemath_special_call('lambert_wm1_prime_branch', nargout, p);
end

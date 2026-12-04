function [y, err] = expint_en(n, x)
%EXPINT_EN Special function expint_en (group: inverse incomplete beta), element by element.
%   Y = ricemath.special.expint_en(n, x) calls the ricemath special C library.
%
%   Inputs (real arrays, dimensionless; scalars broadcast, other sizes must agree):
%     n  real numeric array; integer-valued, 0 to 4294967295
%     x  real numeric array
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

    [y, err] = ricemath_special_call('expint_en', nargout, n, x);
end

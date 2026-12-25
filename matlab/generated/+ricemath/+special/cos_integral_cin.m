function [y, err] = cos_integral_cin(x)
%COS_INTEGRAL_CIN Special function cos_integral_cin (group: out points to four values: Ai, Ai', Bi, Bi'), element by element.
%   Y = ricemath.special.cos_integral_cin(x) calls the ricemath special C library.
%
%   Inputs (real arrays, dimensionless; scalars broadcast, other sizes must agree):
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

    [y, err] = ricemath_special_call('cos_integral_cin', nargout, x);
end

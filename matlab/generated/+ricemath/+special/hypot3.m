function [y, err] = hypot3(x, y, z)
%HYPOT3 Special function hypot3 (group: stable helpers), element by element.
%   Y = ricemath.special.hypot3(x, y, z) calls the ricemath special C library.
%
%   Inputs (real arrays, dimensionless; scalars broadcast, other sizes must agree):
%     x  real numeric array
%     y  real numeric array
%     z  real numeric array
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

    [y, err] = ricemath_special_call('hypot3', nargout, x, y, z);
end

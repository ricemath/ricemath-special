function [y, err] = f_sf(d1, d2, x)
%F_SF Special function f_sf (group: inverse incomplete beta), element by element.
%   Y = ricemath.special.f_sf(d1, d2, x) calls the ricemath special C library.
%
%   Inputs (real arrays, dimensionless; scalars broadcast, other sizes must agree):
%     d1  real numeric array
%     d2  real numeric array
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

    [y, err] = ricemath_special_call('f_sf', nargout, d1, d2, x);
end

function [y, err] = bose_einstein(s, x)
%BOSE_EINSTEIN Special function bose_einstein (group: out points to two values: ln |M|, sign of M), element by element.
%   Y = ricemath.special.bose_einstein(s, x) calls the ricemath special C library.
%
%   Inputs (real arrays, dimensionless; scalars broadcast, other sizes must agree):
%     s  real numeric array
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

    [y, err] = ricemath_special_call('bose_einstein', nargout, s, x);
end

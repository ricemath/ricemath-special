function [y, err] = fermi_dirac_minus_half(x)
%FERMI_DIRAC_MINUS_HALF Special function fermi_dirac_minus_half (group: out points to two values: ln |M|, sign of M), element by element.
%   Y = ricemath.special.fermi_dirac_minus_half(x) calls the ricemath special C library.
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

    [y, err] = ricemath_special_call('fermi_dirac_minus_half', nargout, x);
end

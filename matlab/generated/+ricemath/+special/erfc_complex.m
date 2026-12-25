function [y, err] = erfc_complex(re, im)
%ERFC_COMPLEX Special function erfc_complex (group: out points to two values: the real and the imaginary part), element by element.
%   Y = ricemath.special.erfc_complex(re, im) calls the ricemath special C library.
%
%   Inputs (real arrays, dimensionless; scalars broadcast, other sizes must agree):
%     re  real numeric array
%     im  real numeric array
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

    [y, err] = ricemath_special_call('erfc_complex', nargout, re, im);
end

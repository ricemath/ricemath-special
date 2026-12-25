function [y, err] = dirichlet_l(re, im, q, n)
%DIRICHLET_L Special function dirichlet_l (group: Dirichlet L-function; the character has the Conrey label q, n; out points to two values: the real and the imaginary part), element by element.
%   Y = ricemath.special.dirichlet_l(re, im, q, n) calls the ricemath special C library.
%
%   Inputs (real arrays, dimensionless; scalars broadcast, other sizes must agree):
%     re  real numeric array
%     im  real numeric array
%     q  real numeric array; integer-valued, 0 to 4294967295
%     n  real numeric array; integer-valued, 0 to 4294967295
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

    [y, err] = ricemath_special_call('dirichlet_l', nargout, re, im, q, n);
end

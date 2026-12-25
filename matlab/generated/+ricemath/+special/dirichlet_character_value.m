function [y, err] = dirichlet_character_value(q, n, m)
%DIRICHLET_CHARACTER_VALUE Special function dirichlet_character_value (group: the value chi(m) of the character with the Conrey label q, n; out points to two values: the real and the imaginary part), element by element.
%   Y = ricemath.special.dirichlet_character_value(q, n, m) calls the ricemath special C library.
%
%   Inputs (real arrays, dimensionless; scalars broadcast, other sizes must agree):
%     q  real numeric array; integer-valued, 0 to 4294967295
%     n  real numeric array; integer-valued, 0 to 4294967295
%     m  real numeric array; integer-valued, 0 to 4294967295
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

    [y, err] = ricemath_special_call('dirichlet_character_value', nargout, q, n, m);
end

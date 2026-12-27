function joined = bulk_stats_merge(a, b)
%BULK_STATS_MERGE Join two statistics structs with the same parts.
%   J = ricemath.special.bulk_stats_merge(A, B) gives the counts of both.
%
%   Inputs:
%     a, b  structs from bulk_stats or from call_array, with the same parts
%
%   Outputs:
%     joined  a new struct; a and b do not change
%
%   Errors:
%     ricemath:special:usage  the two structs have different parts, limits or bins
%
% Copyright (c) 2026 Kevin J. Rice

    joined = ricemath_special_mex('stats_merge', a, b);
end

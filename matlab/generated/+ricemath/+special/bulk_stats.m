function stats = bulk_stats(varargin)
%BULK_STATS Empty statistics for ricemath.special.call_array.
%   S = ricemath.special.bulk_stats('Limits', L, 'Histogram', [low high bins], ...
%   'Groups', IDS, 'Summary', TF) makes empty statistics with the parts that are named.
%
%   Inputs:
%     Summary  true (default) or false
%     Limits  up to 16 numbers; each is counted as below and at or above
%     Histogram  [low high bins] with low < high and 1 to 256 bins
%     Groups  one whole number of 0 or more for each row of the whole file
%
%   Outputs:
%     stats  struct with the fields summary, limits, histogram, groups, group_ids
%
%   Errors:
%     ricemath:special:usage  a bad option or a bad value
%
% Copyright (c) 2026 Kevin J. Rice

    opt = struct('Summary', true, 'Limits', [], 'Histogram', [], 'Groups', []);
    if mod(numel(varargin), 2) ~= 0
        error('ricemath:special:usage', 'options are name-value pairs');
    end
    for k = 1:2:numel(varargin)
        if ~ischar(varargin{k}) || ~isfield(opt, varargin{k})
            error('ricemath:special:usage', 'unknown option');
        end
        opt.(varargin{k}) = double(varargin{k + 1});
    end
    stats = ricemath_special_mex('stats_new', double(opt.Summary), opt.Limits(:), ...
                                 opt.Histogram(:), opt.Groups(:));
end

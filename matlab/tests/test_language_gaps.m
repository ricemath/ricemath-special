function test_language_gaps()
    % TEST_LANGUAGE_GAPS Check the documented exceptions for the 17 C exports.
    % Copyright (c) 2026 Kevin J. Rice
    root = fullfile(fileparts(mfilename('fullpath')), '..', '..');
    document = fileread(fullfile(root, 'docs', 'language-coverage.md'));
    names = {'bessel_ik_nu', 'bessel_j_zeros', 'bessel_jy_nu', ...
             'dirichlet_character_info', 'dirichlet_character_value', 'dirichlet_l', ...
             'erf_complex', 'erfc_complex', 'erfi_complex', 'faddeeva_w', ...
             'function_count', 'function_name', 'hurwitz_zeta_complex', 'ln_hyp1f1', ...
             'sin_cos_integral', 'summary_merge', 'zeta_complex'};
    rows = regexp(document, '\| matlab \| ([a-z0-9_]+) \| ([^\n]+) \|', 'tokens');
    covered = cellfun(@(row) row{1}, rows, 'UniformOutput', false);
    assert(isempty(setdiff(names, covered)), 'a MATLAB exception has no coverage row');
    for k = 1:numel(names)
        row = rows(strcmp(covered, names{k}));
        assert(numel(row), 1, ['duplicate exception: ' names{k}]);
        reason = row{1}{2};
        assert(numel(reason) > 30, ['technical reason required: ' names{k}]);
        assert(isempty(regexpi(reason, 'later|not yet|to do', 'once')));
    end
    % Given one removed exception, when compared, then its exact name is missing.
    broken = covered(~strcmp(covered, 'ln_hyp1f1'));
    assert(isequal(setdiff(names, broken), {'ln_hyp1f1'}));
    gap_file = fullfile(root, 'tools', 'language_gaps', 'matlab.txt');
    gaps = regexp(fileread(gap_file), '\s+', 'split');
    assert(isempty(intersect(names, gaps)), 'a documented exception remains in the gap list');
end

%!test
%! % Given the C export exceptions, when coverage is checked, then all 17 have reasons and no gap.
%! test_language_gaps();

function test_coverage()
    % TEST_COVERAGE Every function of the C header has a wrapper, or is in the exception list.
    %   Reads capi/include/ricemath_special.h and the folder matlab/generated/+ricemath/+special.
    %   A second check removes one name from the folder listing and expects the check to name it.
    % Copyright (c) 2026 Kevin J. Rice
    root = fullfile(fileparts(mfilename('fullpath')), '..', '..');
    header = fileread(fullfile(root, 'capi', 'include', 'ricemath_special.h'));
    tokens = regexp(header, 'rm_special_([a-z0-9_]+)\(', 'tokens');
    names = unique(cellfun(@(t) t{1}, tokens, 'UniformOutput', false));
    names = names(cellfun(@isempty, regexp(names, '_f32$', 'once')));
    folder = fullfile(root, 'matlab', 'generated', '+ricemath', '+special');
    listing = dir(fullfile(folder, '*.m'));
    present = cellfun(@(f) f(1:end - 2), {listing.name}, 'UniformOutput', false);
    % Exceptions: C names that have no one-value wrapper. Each group has a reason.
    %   error_kind, error_kind_name, note_text: helpers of the C library for error and note
    %     texts; the package gives the error text in the err output and the note as a warning.
    %   erf_complex, erfc_complex, erfi_complex, faddeeva_w: they take and give complex values;
    %     the wrappers take real arrays only, and docs/matlab.md says to use erf, erfc and erfi.
    %   fresnel, sin_cos_integral: they give a pair of values; the one-value gateway gives the
    %     two parts through fresnel_s and fresnel_c, and sin_integral and cos_integral.
    %   zeta_complex, hurwitz_zeta_complex, dirichlet_l, dirichlet_character_value: they give a
    %     real part and an imaginary part; dirichlet_character_info gives four values; ln_hyp1f1
    %     gives a log and a sign. The one-value call cannot return them (docs/matlab.md).
    %   function_id, function_count, function_arity, function_name, call_batch: the registry and
    %     the bulk call are reached through call_array, not through a wrapper for each name.
    %   call_batch_stats, summary_init, summary_values_get, summary_merge, bulk_stats_merge: they
    %     work on a statistics handle of the C library that the package does not expose.
<<<<<<< HEAD
    %   bessel_jy_nu, bessel_ik_nu: pairs are available through their single-value calls.
    %     bessel_j_zeros needs an order and an output buffer; use bessel_j_zero per index.
    %     These gateway limits are documented in docs/matlab.md.
=======
    %   bessel_jy_nu and bessel_ik_nu give two values; use the individual real-order
    %     functions. bessel_j_zeros takes an integer order and an output length, unlike
    %     the existing fill/zero gateway; use bessel_j_zero for individual zeros.
>>>>>>> 0356db24b13373358c17de4c48119e77ad5cd615
    exceptions = {'error_kind', 'error_kind_name', 'note_text', 'erf_complex', 'erfc_complex', ...
                  'erfi_complex', 'faddeeva_w', 'fresnel', 'sin_cos_integral', ...
                  'bessel_jy_nu', 'bessel_ik_nu', 'bessel_j_zeros', ...
                  'zeta_complex', 'hurwitz_zeta_complex', 'dirichlet_l', ...
                  'dirichlet_character_value', 'dirichlet_character_info', 'ln_hyp1f1', ...
                  'function_id', 'function_count', 'function_arity', 'function_name', ...
                  'call_batch', 'call_batch_stats', 'summary_init', 'summary_values_get', ...
                  'summary_merge', 'bulk_stats_merge', 'bessel_jy_nu', 'bessel_ik_nu', ...
                  'bessel_j_zeros'};
    assert(numel(names) > 100, 'too few functions found in the C header');
    missing = missing_names(names, present, exceptions);
    assert(isempty(missing), ['functions not in matlab/generated: ' strjoin(missing, ', ')]);
    % Given a folder listing without logsumexp, when the check runs, then it names logsumexp.
    broken = present(~strcmp(present, 'logsumexp'));
    missing = missing_names(names, broken, exceptions);
    assert(isequal(missing, {'logsumexp'}), 'the check did not name the removed function');
end

function missing = missing_names(names, present, exceptions)
    % MISSING_NAMES List the C names that have no wrapper and no exception.
    keep = ~ismember(names, present) & ~ismember(names, exceptions);
    missing = names(keep);
end

%!test
%! % Given the C header, when the generated folder is read, then no function is missing.
%! test_coverage();

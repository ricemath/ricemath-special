function test_replay()
    % TEST_REPLAY Replay native fixture bits through every public wrapper.
    %   Run through run_tests or test('test_replay').
    % Copyright (c) 2026 Kevin J. Rice
    path = getenv('RICEMATH_SPECIAL_RESULTS');
    assert(~isempty(path), 'RICEMATH_SPECIAL_RESULTS must name native fixture results');
    root = fullfile(fileparts(mfilename('fullpath')), '..', '..');
    producer = fullfile(root, 'target', 'debug', 'examples', 'fixture_results');
    [status, extra] = system(['"' producer '" --extra']);
    assert(status, 0);
    [counts, seen, failures] = replay(fileread(path));
    [extra_counts, extra_seen, extra_failures] = replay(extra);
    [status, struve] = system(['"' producer '" --struve']);
    assert(status, 0);
    [struve_counts, struve_seen, struve_failures] = replay(struve);
    counts = counts + extra_counts + struve_counts;
    seen = [seen extra_seen struve_seen];
    failures = [failures extra_failures struve_failures];
    fprintf('MATLAB replay: %d rows (f64 %d, f32 %d), %d differences\n', ...
            sum(counts), counts(1), counts(2), numel(failures));
    for k = 1:min(10, numel(failures))
        fprintf('%s\n', failures{k});
    end
    assert(isempty(failures), 'fixture replay differences');
    names = ricemath_special_mex('functions');
    % The Bessel and Airy functions are replayed by test_special.
    % The Lambert W and Voigt functions are replayed by test_special.
    % The zeta zero and Hardy Z functions are replayed by test_zeta.
    % The hypergeometric, polylog, Fermi-Dirac and Bose-Einstein functions: see test_special.
    % The Fresnel, trig integral and Ei functions are replayed by test_trig_ei.
    skip = ['^(bessel_|airy|spherical_bessel_|lambert_|wright_|voigt_|fresnel_|sin_integral|', ...
            'cos_integral|sinh_integral|cosh_integral|trig_integral_|expint_ein|', ...
            'expint_ei|log_integral|hyp1f1|hyperu|hyp2f1|polylog|fermi_dirac|bose_einstein|', ...
            'riemann_siegel_theta|hardy_z|gram_point|zeta_zero|stieltjes_gamma)'];
    names = names(cellfun(@isempty, regexp(names, skip, 'once')));
    % The stable helpers are replayed by test_special.
    stable = {'log1pexp', 'log1mexp', 'logaddexp', 'logsubexp', 'logit', 'expit', 'log_expit', ...
              'xlogy', 'xlog1py', 'entr', 'rel_entr', 'sinc', 'sinc_pi', 'cosm1', 'exprel', ...
              'powm1', 'sqrt1pm1', 'log1pmx', 'hypot3'};
    names = names(~ismember(names, stable));
    % The distribution functions are replayed by SPECIAL-DISTRIBUTION-FUNCTIONS-FORTRAN-COBOL-PERL.
    pending = {'chi2_cdf', 'chi2_sf', 'chi_square_quantile', 'chi_square_quantile_upper', ...
               'poisson_cdf', 'poisson_sf', 'student_t_sf', 'student_t_ppf', ...
               'student_t_two_sided_quantile', 'gamma_dist_cdf', 'gamma_dist_sf', ...
               'gamma_dist_quantile', 'f_quantile', 'f_quantile_upper', 'binomial_sf', ...
               'neg_binomial_cdf'};
    names = names(~ismember(names, pending));
    expected = [strcat('f64:', names) strcat('f32:', names)];
    assert(sort(unique(seen)), sort(expected));
end

function [counts, seen, failures] = replay(text)
    % Check one stream's END count and collect wrapper differences.
    lines = strsplit(strtrim(text), '\n');
    counts = [0 0];
    seen = {};
    failures = {};
    count = 0;
    ended = false;
    for k = 1:numel(lines)
        line = lines{k};
        if strncmp(line, 'END ', 4)
            assert(~ended, 'duplicate END');
            assert(~isempty(regexp(line, '^END [0-9]+$', 'once')), 'bad END');
            assert(count, str2double(line(5:end)));
            ended = true;
            continue
        end
        assert(~ended, 'row after END');
        cells = strsplit(line, '\t');
        assert(numel(cells), 8);
        assert(cells{1}, 'R');
        assert(any(strcmp(cells{2}, {'f64', 'f32'})), 'unknown precision');
        narrow = strcmp(cells{2}, 'f32');
        counts(1 + narrow) = counts(1 + narrow) + 1;
        count = count + 1;
        seen{end + 1} = [cells{2} ':' cells{3}];
        try
            check_row(cells, narrow);
        catch err
            failures{end + 1} = sprintf('line %d %s %s: %s', ...
                                        k, cells{3}, cells{4}, err.message);
        end
    end
    assert(ended, 'missing END');
end

function check_row(cells, narrow)
    % A dash means no value or field; decode only actual hexadecimal values.
    inputs = strsplit(cells{5}, ',');
    args = cellfun(@hex2num, inputs, 'UniformOutput', false);
    if narrow
        args = cellfun(@single, args, 'UniformOutput', false);
    end
    f = str2func(['ricemath.special.' cells{3}]);
    [y, err] = f(args{:});
    code = str2double(cells{6});
    if code == 0
        assert(isempty(err));
        assert(strcmp(num2hex(double(y)), cells{7}), 'result bits');
    else
        assert(isempty(y));
        assert(err.status, code);
        field = cells{8};
        if strcmp(field, '-')
            field = '';
        end
        assert(err.field, field);
        try
            f(args{:});
            error('replay:missingError', 'one-output form did not throw');
        catch thrown
            assert(thrown.identifier, ['ricemath:special:' err.kind_name]);
            assert(thrown.message, err.message);
        end
    end
end

%!test
%! % Given native results, when replay runs, then status, bits and fields match.
%! test_replay();

%!test
%! % Given an unset variable, when replay runs, then its diagnostic names it.
%! previous = getenv('RICEMATH_SPECIAL_RESULTS');
%! unwind_protect
%!   setenv('RICEMATH_SPECIAL_RESULTS', '');
%!   try
%!     test_replay();
%!     assert(false);
%!   catch err
%!     assert(~isempty(strfind(err.message, 'RICEMATH_SPECIAL_RESULTS')));
%!   end
%! unwind_protect_cleanup
%!   setenv('RICEMATH_SPECIAL_RESULTS', previous);
%! end_unwind_protect

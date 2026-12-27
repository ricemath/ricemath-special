function test_uncertain()
    % TEST_UNCERTAIN Check measured scalar structs against tests/data/uncertain_reference.tsv.
    %   Run through run_tests or test('test_uncertain').
    % Copyright (c) 2026 Kevin J. Rice
    test('test_uncertain');
end

%!function m = measured(value, deviation)
%!  m = struct('value', value, 'std_dev', deviation);
%!endfunction

%!function call = reference_call(name, args, deviations, as_struct)
%!  % Build the argument list: structs where as_struct is set, plain numbers elsewhere.
%!  call = cell(1, numel(args));
%!  for k = 1:numel(args)
%!    if as_struct(k)
%!      call{k} = measured(args(k), deviations(k));
%!    else
%!      call{k} = args(k);
%!    end
%!  end
%!endfunction

%!function rows = reference_rows()
%!  root = fullfile(fileparts(which('test_uncertain')), '..', '..');
%!  text = [fileread(fullfile(root, 'tests', 'data', 'uncertain_reference.tsv')) ...
%!          fileread(fullfile(root, 'tests', 'data', 'uncertain_reference_newer.tsv'))];
%!  lines = strsplit(text, "\n");
%!  rows = {};
%!  names = {};
%!  for k = 1:numel(lines)
%!    fields = strsplit(lines{k}, "\t");
%!    if numel(fields) == 4 && lines{k}(1) ~= '#' && ...
%!       numel(fields{1}) > 10 && strcmp(fields{1}(end-9:end), '_propagate')
%!      rows{end + 1} = fields; %#ok<AGROW>
%!      names{end + 1} = fields{1}(1:end-10); %#ok<AGROW>
%!    end
%!  end
%!  % A function with only a _u call in the C library has rows with the _u form
%!  % and no slope in the gateway.
%!  for k = 1:numel(lines)
%!    fields = strsplit(lines{k}, "\t");
%!    if numel(fields) == 4 && lines{k}(1) ~= '#' && numel(fields{1}) > 2 && ...
%!       strcmp(fields{1}(end-1:end), '_u') && ~any(strcmp(names, fields{1}(1:end-2)))
%!      fields{1} = [fields{1}(1:end-2) '_propagate'];
%!      rows{end + 1} = fields; %#ok<AGROW>
%!    end
%!  end
%!endfunction

%!test
%! % Given plain numbers, when the wrappers run, then class and values are those of a plain call.
%! y = ricemath.special.erf(0.5);
%! assert(class(y), 'double');
%! assert(class(ricemath.special.erf(single(0.5))), 'single');
%! assert(y, erf(0.5), 1e-15);
%! try
%!   ricemath.special.gamma('a');
%!   assert(false);
%! catch thrown
%!   assert(thrown.identifier, 'ricemath:special:usage');
%!   assert(thrown.message, 'inputs must be real numeric arrays');
%! end

%!test
%! % Given the reference rows, when scalar structs mix with plain numbers, then results agree.
%! warning('off', 'ricemath:special:near_limit');
%! rows = reference_rows();
%! assert(numel(rows) > 100);
%! seen = {};
%! for k = 1:numel(rows)
%!   name = rows{k}{1}(1:end-10);
%!   args = str2double(strsplit(rows{k}{2}, '|'));
%!   slopes = str2double(strsplit(rows{k}{4}, '|'));
%!   lead = sum(isnan(slopes));
%!   slopes = slopes(lead + 1:end);
%!   seen{end + 1} = name; %#ok<AGROW>
%!   fn = str2func(['ricemath.special.' name]);
%!   plain = num2cell(args);
%!   expected = fn(plain{:});
%!   % All-exact inputs: zero deviations give zero std_dev and the plain value bits.
%!   exact = reference_call(name, args, zeros(size(args)), true(size(args)));
%!   r = fn(exact{:});
%!   assert(r.value, expected);
%!   assert(r.std_dev, 0);
%!   u_only = all(isnan(r.gradient));
%!   if ~u_only
%!     assert(r.gradient(lead + 1:end), slopes, 1e-8 * max(1, abs(slopes)));
%!   end
%!   if any(strcmp(name, {'polylog', 'fermi_dirac', 'bose_einstein'}))
%!     % The real order must be exact; the Rust API reports its unavailable slope as NaN.
%!     assert(all(isnan(r.gradient(1:lead))));
%!   elseif ~u_only
%!     assert(r.gradient(1:lead), zeros(1, lead));
%!   end
%!   % First measured input uncertain, others plain.
%!   deviations = zeros(size(args));
%!   deviations(lead + 1) = 1e-6 * max(1, abs(args(lead + 1)));
%!   flags = [false(1, lead) true false(1, numel(args) - lead - 1)];
%!   mixed = reference_call(name, args, deviations, flags);
%!   m = fn(mixed{:});
%!   assert(m.value, expected);
%!   expected = abs(slopes(1)) * deviations(lead + 1);
%!   assert(m.std_dev, expected, 2e-2 * expected + 1e-300);
%! end
%! assert(numel(unique(seen)) >= 40);

%!test
%! % Given the generated gateway table, when its measured entries are listed, then each has rows.
%! root = fullfile(fileparts(which('test_uncertain')), '..', '..');
%! table = fileread(fullfile(root, 'matlab', 'generated', 'ricemath_special_mex_table.h'));
%! names = regexp(table, '\{"(\w+)", \d, \d, \du, "[\w,]+", rm_uadapt_', 'tokens');
%! names = cellfun(@(c) c{1}, names, 'UniformOutput', false);
%! rows = reference_rows();
%! covered = unique(cellfun(@(r) r{1}(1:end-10), rows, 'UniformOutput', false));
%! assert(sort(names(:)), sort([covered(:); {'expint_e1'}]));

%!test
%! % Given invalid structs, when a function runs, then the error names the reason.
%! try
%!   ricemath.special.erf(struct('value', {1, 2}, 'std_dev', {0, 0}));
%!   assert(false);
%! catch thrown
%!   assert(thrown.identifier, 'ricemath:special:usage');
%!   assert(~isempty(strfind(thrown.message, 'struct arrays')));
%! end
%! bad = {-1, Inf, NaN};
%! for k = 1:numel(bad)
%!   try
%!     ricemath.special.erf(measured(0.5, bad{k}));
%!     assert(false);
%!   catch thrown
%!     assert(thrown.identifier, 'ricemath:special:invalid_input');
%!     assert(~isempty(strfind(thrown.message, 'std_dev')));
%!   end
%! end
%! try
%!   ricemath.special.erf_inv(measured(2, 0.1));
%!   assert(false);
%! catch thrown
%!   assert(thrown.identifier, 'ricemath:special:invalid_input');
%! end
%! try
%!   ricemath.special.gamma(measured(0, 0.1));
%!   assert(false);
%! catch thrown
%!   assert(~isempty(strfind(thrown.identifier, 'ricemath:special:')));
%!   assert(~isempty(thrown.message));
%! end
%! try
%!   ricemath.special.binomial_cdf(measured(1, 0.5), 5, 0.5);
%!   assert(false);
%! catch thrown
%!   assert(thrown.identifier, 'ricemath:special:invalid_input');
%!   assert(~isempty(strfind(thrown.message, 'std_dev')));
%! end

%!test
%! % Given a nominal value whose two-deviation interval leaves its range, then it warns.
%! lastwarn('');
%! r = ricemath.special.erf_inv(measured(0.99, 0.01));
%! [message, id] = lastwarn();
%! assert(id, 'ricemath:special:near_limit');
%! assert(~isempty(strfind(message, 'p')));
%! assert(isfinite(r.value) && isfinite(r.std_dev) && numel(r.gradient) == 1);

%!test
%! % Given a limit and a pole, when a call runs, then the limit warns by name and the pole errors.
%! lastwarn('');
%! r = ricemath.special.gamma_p(2, measured(0.01, 0.01));
%! [message, id] = lastwarn();
%! assert(id, 'ricemath:special:near_limit');
%! assert(~isempty(strfind(message, 'x')));
%! assert(isfinite(r.value) && r.std_dev > 0 && numel(r.gradient) == 2);
%! try
%!   ricemath.special.digamma(measured(-1.01, 0.01));
%!   assert(false);
%! catch thrown
%!   assert(thrown.identifier, 'ricemath:special:unavailable');
%! end
%! % Given exact inputs near a seam, then no note is made and the deviation stays zero.
%! lastwarn('');
%! r = ricemath.special.erf(measured(1, 0));
%! [~, id] = lastwarn();
%! assert(isempty(id));
%! assert(r.std_dev, 0);

%!test
%! % Given a single input, when a measured call runs, then the outputs are single.
%! r = ricemath.special.erf(measured(single(0.5), single(0.1)));
%! assert(class(r.value), 'single');
%! assert(class(r.gradient), 'single');

%!test
%! % Given expint_e1 has no reference rows, then it equals expint_en of order 1 (alias).
%! for x = [0.3 1 2.5]
%!   a = ricemath.special.expint_e1(measured(x, 0.01));
%!   b = ricemath.special.expint_en(1, measured(x, 0.01));
%!   assert(a.value, b.value);
%!   assert(a.std_dev, b.std_dev);
%!   assert(a.gradient, b.gradient(2));
%! end

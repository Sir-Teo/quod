% Reads one call a line and writes its value in one line. A double always carries an
% exponent, so a decimal is never taken for an exact integer.
1;
function s = quoted(v)
  s = ['"' strrep(strrep(v, '\', '\\'), '"', '\"') '"'];
end
function s = one(v)
  if islogical(v)
    s = {'false', 'true'}{v + 1};
  elseif isinteger(v)
    s = sprintf('%d', v);
  elseif iscomplex(v)
    s = ['(' one(real(v)) '+' one(imag(v)) '*I)'];
  elseif isnan(v)
    s = 'NaN';
  elseif isinf(v)
    s = {'Inf', '-Inf'}{(v < 0) + 1};
  else
    s = sprintf('%.17ge0', v);
    if any(s(1:end-2) == 'e')
      s = s(1:end-2);
    end
  end
end
function s = packed(v, flat)
  if ischar(v)
    s = quoted(v);
  elseif iscell(v)
    s = ['[' strjoin(cellfun(@(e) packed(e, flat), v(:)', 'UniformOutput', false), ',') ']'];
  elseif isstruct(v) || isobject(v) || is_function_handle(v)
    error('this kind of value is not returned');
  elseif isempty(v)
    s = '[]';
  else
    v = full(v);
    if isscalar(v) && flat
      s = one(v);
    elseif isvector(v) && flat
      s = ['[' strjoin(arrayfun(@one, v(:).', 'UniformOutput', false), ',') ']'];
    else
      rows = {};
      for i = 1:rows_of(v)
        rows{end+1} = ['[' strjoin(arrayfun(@one, v(i, :), 'UniformOutput', false), ',') ']'];
      end
      s = ['[' strjoin(rows, ',') ']'];
    end
  end
end
function n = rows_of(v)
  n = size(v, 1);
end
warning('off', 'all');
more off
while ischar(judge_line = fgetl(stdin))
  if isempty(judge_line)
    continue  % fgetl waits for the sign after the line, so an empty line follows each question
  end
  judge_parts = strsplit(judge_line, char(29), 'CollapseDelimiters', false);
  judge_setup = strrep(judge_parts{2}, char(30), "\n");
  judge_code = strrep(judge_parts{3}, char(30), "\n");
  try
    if ! isempty(judge_setup)
      eval([judge_setup ';']);
    end
    judge_value = eval(judge_code);
    printf('\n@V %s\n', packed(judge_value, judge_parts{1} == '1'));
  catch judge_error
    printf('\n@E %s\n', strrep(judge_error.message, "\n", ' '));
  end
  printf('@Z\n');
  fflush(stdout);
  clear -x judge_line
end

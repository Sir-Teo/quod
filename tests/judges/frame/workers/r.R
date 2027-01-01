# Reads one call a line and writes its value in one line. A double always carries an exponent.
options(warn = -1)
one <- function(v) {
  if (is.character(v)) return(paste0('"', gsub('"', '\\"', gsub('\\', '\\\\', v, fixed = TRUE), fixed = TRUE), '"'))
  if (is.complex(v)) return(paste0('(', one(Re(v)), '+', one(Im(v)), '*I)'))
  if (is.na(v)) return('NaN')
  if (is.logical(v)) return(if (v) 'true' else 'false')
  if (is.infinite(v)) return(if (v > 0) 'Inf' else '-Inf')
  if (is.integer(v)) return(format(v, scientific = FALSE))
  s <- sprintf('%.17g', v)
  if (grepl('e', s)) s else paste0(s, 'e0')
}
packed <- function(v) {
  if (is.null(v)) return('@0')
  if (is.factor(v)) v <- as.character(v)
  if (is.data.frame(v)) v <- as.matrix(v)
  if (is.list(v)) return(paste0('[', paste(vapply(v, packed, ''), collapse = ','), ']'))
  if (length(dim(v)) == 2) return(paste0('[', paste(vapply(seq_len(nrow(v)), function(i) paste0('[', paste(vapply(v[i, ], one, ''), collapse = ','), ']'), ''), collapse = ','), ']'))
  if (length(v) == 1) return(one(v))
  paste0('[', paste(vapply(v, one, ''), collapse = ','), ']')
}
judge_in <- file('stdin', 'r')
while (length(judge_line <- readLines(judge_in, 1)) == 1) {
  judge_text <- gsub('\x1e', '\n', gsub('\x1d', '\n', judge_line, fixed = TRUE), fixed = TRUE)
  judge_out <- tryCatch(paste('@V', packed(eval(parse(text = judge_text), new.env()))), error = function(e) paste('@E', gsub('\n', ' ', conditionMessage(e))))
  cat('\n', judge_out, '\n@Z\n', sep = '')
  flush(stdout())
}

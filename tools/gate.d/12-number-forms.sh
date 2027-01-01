step "Number forms: f64, f32, uncertain, ratio and integer"
python3 -I tools/gen_number_forms.py --check --complete
python3 -I tools/gen_capi_number_forms.py --check
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include -fsyntax-only capi/tests/number_forms.c
python3 -I tools/gen_wasm_number_forms.py --check

step "Python: generated number-type dispatch metadata"
python3 -I tools/gen_python_number_forms.py --check

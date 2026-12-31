# Language coverage

Each language folder of this library offers the functions of the C header. A function that a
language does not have, and that cannot be there, has a row in the table below with the technical
reason. A function that is not written yet is in `tools/language_gaps/LANGUAGE.txt` (one file for each language), and the list only
becomes shorter.

| language | function | reason |
| --- | --- | --- |
| ada | dirichlet_character_info | the name is Ricemath_Special.Zeta_Complex.Make_Character with Is_Principal, Is_Even, Order and Conductor |
| ada | dirichlet_character_value | the name is Ricemath_Special.Zeta_Complex.Value after Make_Character |
| ada | bose_einstein_propagate | the name is Ricemath_Special.Uncertain.Bose_Einstein (Measured overload) |
| ada | bose_einstein_u | the name is Ricemath_Special.Uncertain.Bose_Einstein (Measured overload) |
| ada | fermi_dirac_propagate | the name is Ricemath_Special.Uncertain.Fermi_Dirac (Measured overload) |
| ada | fermi_dirac_u | the name is Ricemath_Special.Uncertain.Fermi_Dirac (Measured overload) |
| ada | hyp1f1_u | the name is Ricemath_Special.Uncertain.Hyp1F1 (Measured overload) |

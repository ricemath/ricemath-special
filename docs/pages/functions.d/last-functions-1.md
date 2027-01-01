## Bulk catalogue in C#, Go and Java

C# exposes `SpecialFunctions.FunctionCount()` and `SpecialFunctions.FunctionName(id)`.
Go exposes `specialcgo.FunctionCount()` and `specialcgo.FunctionName(id)` with the `ricemath_capi` build tag.
Java exposes `Special.functionCount()` and `Special.functionName(id)`.
The count covers the bulk catalogue; valid ids run from zero through count minus one.
The name is the C name accepted by the bulk call. An invalid id returns a Go error or throws the language's exception.
Summary-only objects join through C# `BulkStatistics.Merge`, Go `specialcgo.Statistics.Merge`,
and Java `BulkStatistics.merge`.

Imports System.Globalization
Imports System.IO
Imports System.Reflection
Imports System.Text.RegularExpressions
Imports RiceMath.Special

' Visual Basic checks of the C# assembly. Run from the root of the repository.
' One function of each form: numbers, Single, array, structure, measured number, rejected input.
Module Program

    Function Main() As Integer
        Try
            Numbers(False)
            Numbers(True)
            ArrayCall()
            StructureResult()
            MeasuredNumber()
            RejectedInput()
            PageNames()
            Console.WriteLine("vb tests: all passed")
            Return 0
        Catch ex As Exception
            Console.Error.WriteLine("vb tests: FAILED: " & ex.ToString())
            Return 1
        End Try
    End Function

    Private Sub Require(ok As Boolean, message As String)
        If Not ok Then
            Throw New InvalidOperationException(message)
        End If
    End Sub

    Private Function Number(text As String) As Double
        Select Case text
            Case "nan"
                Return Double.NaN
            Case "inf"
                Return Double.PositiveInfinity
            Case "-inf"
                Return Double.NegativeInfinity
            Case Else
                Return Double.Parse(text, CultureInfo.InvariantCulture)
        End Select
    End Function

    Private Function DataRows(path As String) As List(Of String())
        Dim rows As New List(Of String())
        For Each line As String In File.ReadLines(path)
            If line.Length = 0 OrElse line.StartsWith("#", StringComparison.Ordinal) OrElse line.StartsWith("function", StringComparison.Ordinal) Then
                Continue For
            End If
            rows.Add(line.Split(ChrW(9)))
        Next
        Return rows
    End Function

    ' Numbers only (Double) and Single: gamma, ln_gamma and erf, at the tolerance of the C# test.
    Private Sub Numbers(isSingle As Boolean)
        Dim path As String = If(isSingle, "tests/fixtures/values_f32.tsv", "tests/fixtures/values.tsv")
        Dim count As Integer = 0
        For Each row As String() In DataRows(path)
            If row(0) <> "gamma" AndAlso row(0) <> "ln_gamma" AndAlso row(0) <> "erf" Then
                Continue For
            End If
            Dim x As Double = Number(row(1))
            Dim actual As Double
            Try
                If isSingle Then
                    Dim f As Single = CSng(x)
                    Select Case row(0)
                        Case "gamma"
                            actual = SpecialFunctions.Gamma(f)
                        Case "ln_gamma"
                            actual = SpecialFunctions.LnGamma(f)
                        Case Else
                            actual = SpecialFunctions.Erf(f)
                    End Select
                Else
                    Select Case row(0)
                        Case "gamma"
                            actual = SpecialFunctions.Gamma(x)
                        Case "ln_gamma"
                            actual = SpecialFunctions.LnGamma(x)
                        Case Else
                            actual = SpecialFunctions.Erf(x)
                    End Select
                End If
            Catch ex As SpecialException
                Require(row(4) <> "-", "unexpected error " & ex.Message)
                Continue For
            End Try
            Require(row(4) = "-", "expected an error: " & row(0) & " " & row(1))
            Dim epsilon As Double = Math.ScaleB(1.0, If(isSingle, -23, -52))
            Dim bound As Double = Number(row(8)) * epsilon * Number(row(7))
            Require(Math.Abs(actual - Number(row(5))) <= bound, "oracle " & row(0) & " " & row(1))
            count += 1
        Next
        Require(count >= 10, "too few rows replayed: " & count.ToString(CultureInfo.InvariantCulture))
        Console.WriteLine("numbers " & If(isSingle, "Single", "Double") & ": " & count.ToString(CultureInfo.InvariantCulture) & " rows")
    End Sub

    ' Array form: a bad row is marked, a good row has the bits of the plain call.
    Private Sub ArrayCall()
        Dim x As Double() = {1.0, 2.5, Double.NaN, 4.0}
        Dim result = SpecialFunctions.CallArray("ln_gamma", x)
        Require(result.Value.Length = 4 AndAlso result.Status.Length = 4, "array lengths")
        For i As Integer = 0 To 3
            If i = 2 Then
                Require(result.Status(i) = 1 AndAlso Double.IsNaN(result.Value(i)), "bad row is marked")
            Else
                Require(result.Status(i) = 0, "status")
                Require(BitConverter.DoubleToInt64Bits(result.Value(i)) = BitConverter.DoubleToInt64Bits(SpecialFunctions.LnGamma(x(i))), "bits")
            End If
        Next
        Console.WriteLine("array: ok")
    End Sub

    ' Structure form: a tuple of four values for a Dirichlet character.
    Private Sub StructureResult()
        Dim count As Integer = 0
        For Each r As String() In DataRows("tests/data/zeta_complex/dirichlet_characters.tsv")
            If r(0) <> "dirichlet_props" Then
                Continue For
            End If
            Dim info = SpecialFunctions.DirichletCharacterInfo(CUInt(Number(r(1))), CUInt(Number(r(2))))
            Require(info.IsEven = (Number(r(5)) > 0.5) AndAlso info.IsPrincipal = (Number(r(6)) > 0.5) _
                AndAlso info.Order = CUInt(Number(r(3))) AndAlso info.Conductor = CUInt(Number(r(4))), "dirichlet_props " & String.Join(" ", r))
            count += 1
        Next
        Require(count > 0, "no dirichlet_props row")
        Console.WriteLine("structure: " & count.ToString(CultureInfo.InvariantCulture) & " rows")
    End Sub

    ' Measured number: value and gradient of erf at the tolerance of the C# test.
    Private Sub MeasuredNumber()
        Dim count As Integer = 0
        For Each c As String() In DataRows("tests/data/uncertain_reference.tsv")
            If c(0) <> "erf" Then
                Continue For
            End If
            Dim x As Double = Number(c(1))
            Dim want As Double = Number(c(2))
            Dim slope As Double = Number(c(3))
            Dim result As MeasuredResult = SpecialFunctions.Erf(New Measured(x, 0.01))
            Require(Math.Abs(result.Value - want) <= 1.0E-12 * Math.Abs(want) + 1.0E-300, "value " & c(1))
            Require(Math.Abs(result.Gradient(0) - slope) <= 1.0E-9 * Math.Abs(slope) + 1.0E-300, "gradient " & c(1))
            Require(Math.Abs(result.StdDev - Math.Abs(slope) * 0.01) <= 1.0E-9 * Math.Abs(slope) * 0.01 + 1.0E-300, "std_dev " & c(1))
            count += 1
        Next
        Require(count > 0, "no erf row")
        Dim bad As Boolean = False
        Try
            Dim unused As New Measured(0.5, -1.0)
            Require(unused.Value = 0.5, "unreachable")
        Catch ex As SpecialException
            bad = ex.Kind = SpecialErrorKind.BadStdDev AndAlso ex.Field = "std_dev"
        End Try
        Require(bad, "negative std_dev")
        Console.WriteLine("measured: " & count.ToString(CultureInfo.InvariantCulture) & " rows")
    End Sub

    ' Rejected input: the exception has the kind and the field.
    Private Sub RejectedInput()
        Dim caught As Boolean = False
        Try
            SpecialFunctions.Beta(2.0, -1.0)
        Catch ex As SpecialException
            caught = True
            Require(ex.Kind = SpecialErrorKind.InvalidInput, "kind")
            Require(ex.Field = "b" AndAlso ex.ArgumentPosition = 1 AndAlso ex.Reason.Length > 0, "field")
        End Try
        Require(caught, "no exception")
        Require(SpecialFunctions.Gamma(5.0) = 24.0, "process survives")
        Console.WriteLine("rejected input: ok")
    End Sub

    ' Each function name of a heading of the page is a method of the assembly.
    Private Sub PageNames()
        Dim methods As New HashSet(Of String)(StringComparer.Ordinal)
        For Each m As MethodInfo In GetType(SpecialFunctions).GetMethods(BindingFlags.Public Or BindingFlags.Static)
            methods.Add(m.Name)
        Next
        Dim count As Integer = 0
        For Each line As String In File.ReadLines("vb/README.md")
            Dim found As Match = Regex.Match(line, "^### ([A-Z][A-Za-z0-9]*)\s*$")
            If found.Success Then
                Require(methods.Contains(found.Groups(1).Value), "the page names a missing function: " & found.Groups(1).Value)
                count += 1
            End If
        Next
        Require(count > 100, "too few function headings on the page: " & count.ToString(CultureInfo.InvariantCulture))
        Console.WriteLine("page: " & count.ToString(CultureInfo.InvariantCulture) & " function names exist")
    End Sub

End Module

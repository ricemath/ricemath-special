import com.ricemath.special.Measured
import com.ricemath.special.SpecialException
import com.ricemath.special.kotlin.Special
import java.io.File
import java.lang.reflect.InvocationTargetException
import kotlin.math.abs
import kotlin.math.pow
import kotlin.math.sqrt

private const val WRAPPER = "kotlin/src/main/kotlin/com/ricemath/special/kotlin/Special.kt"
private const val PREPARATION = "<!-- package: in preparation -->"

private fun require(ok: Boolean, message: () -> String) {
    if (!ok) throw AssertionError(message())
}

private fun camel(snake: String): String {
    val out = StringBuilder()
    var up = false
    for (c in snake) {
        if (c == '_') up = true else { out.append(if (up) c.uppercaseChar() else c); up = false }
    }
    return out.toString()
}

private fun number(text: String): Double = when (text) {
    "nan" -> Double.NaN
    "inf" -> Double.POSITIVE_INFINITY
    "-inf" -> Double.NEGATIVE_INFINITY
    else -> text.toDouble()
}

private fun dataLines(path: String): List<String> =
    File(path).readLines().filter { !it.startsWith("#") && !it.startsWith("function") && it.isNotBlank() }

private fun call(name: String, single: Boolean, values: List<String>): Number {
    val types = values.mapIndexed { i, _ ->
        if (i == 0 && (name == "expint_en" || name == "polygamma")) Long::class.javaPrimitiveType!!
        else if (single) Float::class.javaPrimitiveType!! else Double::class.javaPrimitiveType!!
    }
    val args: List<Any> = values.mapIndexed { i, v ->
        if (i == 0 && (name == "expint_en" || name == "polygamma")) v.toLong()
        else if (single) number(v).toFloat() else number(v)
    }
    try {
        return Special::class.java.getMethod(camel(name), *types.toTypedArray())
            .invoke(Special, *args.toTypedArray()) as Number
    } catch (e: InvocationTargetException) {
        throw e.cause ?: e
    }
}

private val replayed = mutableSetOf<String>()

private fun reference(path: String) {
    var count = 0
    for (line in File(path).readLines().filter { it.isNotBlank() }) {
        val row = line.split("\t")
        val single = row[1] == "f32"
        replayed += camel(row[0])
        try {
            val result = call(row[0], single, row[2].split(","))
            require(row[3].toInt() == 0) { "expected C error: $line" }
            val actual = if (single) result.toFloat().toRawBits().toLong() and 0xffffffffL
            else result.toDouble().toRawBits()
            require(actual == java.lang.Long.parseUnsignedLong(row[4], 16)) { "C bits: $line" }
        } catch (error: SpecialException) {
            require(error.code == row[3].toInt()) { "C code: $line" }
            require(error.field == row[5] && error.reason == row[6]) { "C detail: $line" }
        }
        count++
    }
    require(count >= 192) { "incomplete C reference" }
    println("C reference: $count calls")
}

private fun fixtures(single: Boolean) {
    val eps = if (single) 2.0.pow(-23) else 2.0.pow(-52)
    var count = 0
    for (line in dataLines("tests/fixtures/values" + (if (single) "_f32" else "") + ".tsv")) {
        val row = line.split("\t")
        val arguments = mutableListOf<String>()
        var i = 1
        while (i <= 3 && row[i] != "-") arguments.add(row[i++])
        replayed += camel(row[0])
        try {
            val actual = call(row[0], single, arguments).toDouble()
            require(row[4] == "-") { "expected error $line" }
            val expected = number(row[5])
            val bound = number(row[8]) * eps * number(row[7])
            require(abs(actual - expected) <= bound) { "oracle $line actual=$actual" }
            if (row[9] != "-") {
                val other = number(row[9])
                require(abs(actual - other) <= bound + abs(other - expected)) { "scipy $line" }
            }
        } catch (error: SpecialException) {
            require(row[4] != "-") { "unexpected $error for $line" }
            val invalid = row[4].startsWith("InvalidInput:")
            require(error.kind == (if (invalid) SpecialException.Kind.INVALID_INPUT
                else SpecialException.Kind.NO_VALUE)) { "error kind $line" }
            if (invalid) require(error.field == row[4].substring(13)) { "field $line" }
        }
        count++
    }
    require(count > 3000) { "incomplete replay: $count" }
    println("replay " + (if (single) "float" else "double") + ": $count rows")
}

private fun uncertain(path: String, minimum: Int) {
    var rows = 0
    val methods = Special::class.java.methods
    for (line in File(path).readLines()) {
        if (line.startsWith("#") || line.isBlank()) continue
        val c = line.split("\t")
        if (c[0].endsWith("_u") || c[0].endsWith("_propagate")) continue
        val xs = c[1].split("|")
        val ds = c[3].split("|")
        val integer = ds.map { it == "-" }
        val name = camel(c[0])
        // An integer input is a long, or a Measured without uncertainty when no overload takes a long.
        fun find(allMeasured: Boolean) = methods.firstOrNull { m ->
            m.name == name && m.parameterCount == xs.size && m.parameterTypes.withIndex().all { (i, t) ->
                if (integer[i] && !allMeasured) t == Long::class.javaPrimitiveType else t == Measured::class.java
            }
        }
        var m = find(false)
        var allMeasured = false
        if (m == null) { allMeasured = true; m = find(true) }
        require(m != null) { "no overload for ${c[0]} with ${xs.size} inputs" }
        replayed += name
        val args = xs.indices.map { i ->
            val x = xs[i].toDouble()
            if (integer[i] && !allMeasured) x.toLong() else if (integer[i]) Measured.exact(x) else Measured(x, 0.01)
        }
        val r = try {
            m!!.invoke(Special, *args.toTypedArray()) as com.ricemath.special.MeasuredResult
        } catch (e: InvocationTargetException) {
            throw AssertionError("${c[0]}(${c[1]}): ${e.cause}", e.cause)
        }
        val value = c[2].toDouble()
        require(abs(r.value() - value) <= 1e-12 * abs(value) + 1e-300) { "${c[0]}(${c[1]}) value ${r.value()} vs $value" }
        val g = r.gradient()
        val measuredCount = integer.count { !it }
        require(g.isEmpty() || g.size == (if (allMeasured) xs.size else measuredCount)) { "${c[0]} gradient length" }
        var variance = 0.0
        var k = 0
        for (i in ds.indices) {
            if (integer[i]) { if (allMeasured) k++; continue }
            val want = ds[i].toDouble()
            require(g.isEmpty() || abs(g[k] - want) <= 1e-9 * abs(want) + 1e-300) { "${c[0]}(${c[1]}) gradient $k vs $want" }
            variance += (want * 0.01) * (want * 0.01)
            k++
        }
        val sd = sqrt(variance)
        require(abs(r.stdDev() - sd) <= 1e-9 * sd + 1e-300) { "${c[0]}(${c[1]}) stdDev ${r.stdDev()} vs $sd" }
        rows++
    }
    require(rows >= minimum) { "rows replayed $rows" }
    println("replayed $rows uncertain rows from $path")
}

private fun wrapperNames(): List<String> =
    Special::class.java.declaredMethods.filter { !it.isSynthetic }.map { it.name }.distinct().sorted()

private fun replay(args: List<String>) {
    reference(args[0])
    fixtures(false)
    fixtures(true)
    uncertain("tests/data/uncertain_reference.tsv", 100)
    uncertain("tests/data/uncertain_reference_newer.tsv", 40)
    val without = wrapperNames().filter { it !in replayed }
    println("no replay data for ${without.size} functions: no row of the replay tables calls them (not a failure)")
    for (name in without) println("no replay data: $name")
}

private fun coverage() {
    val names = sortedSetOf<String>()
    for (header in listOf("capi/include/ricemath_special.h", "capi/include/ricemath_special_uncertain.h")) {
        Regex("""\b(rm_special_\w+)\s*\(""").findAll(File(header).readText()).forEach { names += it.groupValues[1] }
    }
    require(names.isNotEmpty()) { "no function name in the C headers" }
    val wrapper = File(WRAPPER).readText()
    val listed = File("kotlin/not-in-this-package.tsv").readLines().filter { it.isNotBlank() }.associate {
        val cols = it.split("\t")
        cols[0] to cols.getOrElse(1) { "" }
    }
    for ((name, reason) in listed) require(reason.isNotBlank()) { "no reason for $name in not-in-this-package.tsv" }
    val missing = names.filter { !wrapper.contains("`$it`") && it !in listed }
    require(missing.isEmpty()) { "no Kotlin call and no line in not-in-this-package.tsv for: " + missing.joinToString(", ") }
    val both = names.filter { wrapper.contains("`$it`") && it in listed }
    require(both.isEmpty()) { "called in Kotlin and listed as missing: " + both.joinToString(", ") }
    println("coverage: ${names.size - listed.size} C functions called, ${listed.size} listed in not-in-this-package.tsv")
}

private fun errors() {
    try {
        Special.beta(a = 2.0, b = -1.0)
        throw AssertionError("no error")
    } catch (e: SpecialException) {
        require(e.kind == SpecialException.Kind.INVALID_INPUT && e.field == "b") { "beta error: $e" }
    }
    try {
        Special.erfInv(Measured(1.5, 0.01))
        throw AssertionError("no error")
    } catch (e: SpecialException) {
        require(e.kind == SpecialException.Kind.INVALID_INPUT) { "kind ${e.kind}" }
        require(e.field.isNotEmpty() && e.message!!.contains(e.field)) { "names the input: ${e.message}" }
        require(e.reason.isNotEmpty() && e.message!!.contains(e.reason)) { "names the reason: ${e.message}" }
    }
    try {
        Measured(1.0, -1.0)
        throw AssertionError("no error")
    } catch (e: SpecialException) {
        require(e.kind == SpecialException.Kind.BAD_STD_DEV) { "kind ${e.kind}" }
    }
    val bulk = Special.callArray("ln_gamma", doubleArrayOf(1.0, 2.5, Double.NaN, 4.0))
    require(bulk.status().toList() == listOf(0, 0, 1, 0)) { "bulk status ${bulk.status().toList()}" }
    require(bulk.value()[2].isNaN()) { "bad row has NaN" }
    val summary = Special.bulkStatistics().use { stats ->
        Special.callArrayStats("erf", stats, 0L, false, doubleArrayOf(0.5, 1.0))
        stats.summary()
    }
    require(summary.count() == 2L) { "statistics count ${summary.count()}" }
    println("errors ok")
}

private fun page() {
    val page = File("kotlin/README.md").readText()
    require(!page.contains(PREPARATION)) { "the page still has the in preparation line" }
    require(page.contains("## Release notes") && page.contains("## Complete example")) { "page parts" }
    val missing = wrapperNames().filter { !page.contains("`Special.$it`") }
    require(missing.isEmpty()) { "no table line for: " + missing.joinToString(", ") }
    require(page.contains("`Special.bulkStatistics`")) { "no table line for bulkStatistics" }
    for (name in listOf("callArray", "callArrayStats")) require(page.contains("`Special.$name`")) { "bulk $name" }
    println("page ok")
}

fun main(args: Array<String>) {
    when (args.firstOrNull()) {
        "coverage" -> coverage()
        "replay" -> replay(args.drop(1))
        "errors" -> errors()
        "page" -> page()
        else -> throw IllegalArgumentException("test name: coverage, replay, errors or page")
    }
}

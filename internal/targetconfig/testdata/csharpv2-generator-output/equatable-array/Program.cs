using System;
using System.Collections.Immutable;
using Widgets.Generators;

var empty = EquatableArray<int>.Empty;
var unset = default(EquatableArray<int>);

Check(unset.Equals(empty), "default equals Empty");
Check(unset.GetHashCode() == empty.GetHashCode(), "default and Empty hash alike");
Check(
    new EquatableArray<int>(ImmutableArray.Create(1, 2)).GetHashCode()
        == new EquatableArray<int>(ImmutableArray.Create(1, 2)).GetHashCode(),
    "equal arrays hash alike");

try
{
    _ = unset[0];
    Check(false, "indexing default throws");
}
catch (IndexOutOfRangeException)
{
}

Console.WriteLine("OK");

static void Check(bool condition, string expectation)
{
    if (!condition)
    {
        Console.Error.WriteLine($"FAIL: {expectation}");
        Environment.Exit(1);
    }
}

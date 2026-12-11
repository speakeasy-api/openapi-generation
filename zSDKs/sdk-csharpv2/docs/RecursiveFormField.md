# RecursiveFormField

A form field schema that can be recursive - the array type variant contains an array of RecursiveFormField items.


## Supported Types

Create a `RecursiveFormField` with one of these factory methods (signatures, not runnable examples):

### Text

```csharp
public static RecursiveFormField CreateText(RecursiveFormFieldText text)
```

### Number

```csharp
public static RecursiveFormField CreateNumber(RecursiveFormFieldNumber number)
```

### Array

```csharp
public static RecursiveFormField CreateArray(RecursiveFormFieldArray array)
```

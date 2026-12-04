# الفصل 2: المتغيرات والأنواع والدوال والتحكم في التدفق

## ستتعلم

- كيف تُنشئ `let` و`mut` و`const` القيم، ولماذا المتغيرات غير قابلة للتغيير افتراضياً.
- الأنواع الأساسية: الأعداد الصحيحة، والعشرية، والمنطقية (bool)، والحرف (char)، والمجموعات (tuples)، والمصفوفات (arrays).
- كيف تكتب الدوال والتحكم في التدفق بـ `if` و`loop` و`while` و`for`.

## المتغيرات غير قابلة للتغيير افتراضياً

```rust
fn main() {
    let x = 5;
    println!("x = {x}");
}
```

تُنشئ `let` **متغيراً (variable)**. تجعله Rust *غير قابل للتغيير (immutable)* افتراضياً: بمجرد أن تُعيَّن قيمته لا يمكن تغييرها. هذا مقصود، فمعظم الأخطاء تنتج عن تغيّر قيمة لم يتوقعه أحد.

إذا احتجت إلى تغيير القيمة، فأضف `mut`:

```rust
fn main() {
    let mut score = 0;
    score += 10;
    score += 5;
    println!("score = {score}");
}
```

محاولة تغيير متغير غير قابل للتغيير خطأ في الترجمة:

```rust,fails
fn main() {
    let x = 5;
    x = 6;
    println!("x = {x}");
}
```

يقول الخطأ `cannot assign twice to immutable variable`. أضف `mut` إذا كنت تقصد التغيير.

### إعادة التعريف (Shadowing)

يمكنك التصريح بمتغير جديد بالاسم نفسه. هذا يسمى **shadowing**. المتغير الجديد يحجب القديم، وقد يكون له نوع مختلف:

```rust
fn main() {
    let spaces = "   ";
    let spaces = spaces.len();
    println!("spaces = {spaces}");
}
```

يختلف shadowing عن `mut` لأنه ينشئ متغيراً جديداً، لذلك يمكن أن يتغير النوع.

### الثوابت

قيم `const` تُحدَّد وقت الترجمة. يجب كتابة نوعها صراحةً، وتُكتب أسماؤها بصيغة `SCREAMING_SNAKE_CASE`:

```rust
const MAX_USERS: u32 = 1_000;

fn main() {
    println!("max = {MAX_USERS}");
}
```

الشرطة السفلية في `1_000` للتوضيح فقط.

## الأنواع

Rust **ذات أنواع ثابتة (statically typed)**: لكل قيمة نوع معروف وقت الترجمة. غالباً يستنتج المترجم النوع بنفسه، لكن يمكنك كتابته.

| النوع | المعنى | مثال |
| --- | --- | --- |
| `i32` | عدد صحيح بإشارة، 32 بت (الافتراضي للأعداد الصحيحة) | `-7` |
| `u8`، `u32`، `u64` | أعداد صحيحة بدون إشارة (لا تكون سالبة) | `255` |
| `f64` | عدد عشري (الافتراضي للكسور) | `3.14` |
| `bool` | `true` أو `false` | `true` |
| `char` | حرف Unicode واحد، 4 بايت | `'ع'`، `'🦀'` |

```rust
fn main() {
    let age: u8 = 30;
    let temperature: f64 = -4.5;
    let is_student = false;
    let grade: char = 'A';

    println!("{age} {temperature} {is_student} {grade}");
}
```

### الفيض (Overflow)

لكل عدد صحيح مدى ثابت. `u8` يحمل من 0 إلى 255. تجاوز هذا الحد هو **overflow**. في البناء التصحيحي (debug) تتوقف Rust بـ panic، وفي البناء النهائي (release) تلتف القيمة. استخدام `checked_add` يجعل النتيجة صريحة:

```rust
fn main() {
    let level: u8 = 250;
    match level.checked_add(10) {
        Some(value) => println!("new level {value}"),
        None => println!("level would overflow"),
    }
}
```

تُرجع `checked_add` قيمة من نوع `Option`، وسيشرحها الفصل 5 بالتفصيل.

### المجموعات (Tuples) والمصفوفات (Arrays)

**المجموعة (tuple)** تجمع قيماً من أنواع مختلفة. حجمها ثابت.

```rust
fn main() {
    let user = ("Ada", 36, true);
    let (name, age, active) = user;
    println!("{name} is {age}, active = {active}");
    println!("first field: {}", user.0);
}
```

**المصفوفة (array)** تحمل قيماً من النوع نفسه بطول ثابت:

```rust
fn main() {
    let days = ["Mon", "Tue", "Wed"];
    println!("first day: {}", days[0]);
    println!("count: {}", days.len());
}
```

الوصول إلى فهرس خارج النطاق (`days[10]`) يسبب panic وقت التشغيل. ستجد فصولاً لاحقة طرقاً أكثر أماناً.

## الدوال

تأخذ الدالة معاملات بأنواع محددة، وقد تُرجع قيمة. يأتي نوع الإرجاع بعد `->`:

```rust
fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn main() {
    let total = add(2, 3);
    println!("total = {total}");
}
```

آخر تعبير في الدالة يُرجَع **إذا لم يكن متبوعاً بفاصلة منقوطة**. `a + b` يُرجع المجموع. إضافة فاصلة منقوطة، `a + b;`، تحوّله إلى عبارة لا تُرجع شيئاً، وسيخبرك المترجم بعدم تطابق الأنواع.

استخدم `return` للخروج المبكر:

```rust
fn sign(n: i32) -> &'static str {
    if n < 0 {
        return "negative";
    }
    "zero or positive"
}

fn main() {
    println!("{}", sign(-3));
}
```

`&'static str` مرجع لنص يعيش طوال عمر البرنامج. يشرح الفصلان 3 و9 ذلك.

## التحكم في التدفق

### `if` تعبير

`if` ينتج قيمة، لذلك يمكنك إسناد نتيجته:

```rust
fn main() {
    let number = 7;
    let size = if number > 5 { "big" } else { "small" };
    println!("{number} is {size}");
}
```

يجب أن ينتج الفرعان النوع نفسه.

### `loop` و`while` و`for`

```rust
fn main() {
    // loop runs forever until break; it can return a value
    let mut counter = 0;
    let doubled = loop {
        counter += 1;
        if counter == 4 {
            break counter * 2;
        }
    };
    println!("doubled = {doubled}");

    // while runs while the condition holds
    let mut n = 3;
    while n > 0 {
        println!("countdown {n}");
        n -= 1;
    }

    // for walks through a range or a collection
    for i in 1..=3 {
        println!("step {i}");
    }
}
```

`1..3` لا يشمل 3، و`1..=3` يشمله. فضّل `for` على `while` عند التكرار على شيء ما: لا يمكن أن تنسى التقدم.

## جرّب بنفسك

1. اكتب دالة `celsius_to_fahrenheit(c: f64) -> f64` باستخدام `c * 9.0 / 5.0 + 32.0`.
2. اطبع جدول ضرب من 1 إلى 5 باستخدام حلقات `for` متداخلة.
3. استخدم `if` كتعبير لطباعة `even` أو `odd` للأعداد من 1 إلى 10.
4. حاول تغيير متغير غير قابل للتغيير واقرأ الخطأ.

## نقطة تحقق

1. لماذا تفيد الغيرية الافتراضية في Rust؟
2. ما الفرق بين shadowing و`mut`؟
3. ماذا يحدث إذا أضفت فاصلة منقوطة بعد آخر سطر في دالة تُرجع قيمة؟

# الفصل 5: Option وResult ومعالجة الأخطاء

## ستتعلم

- لماذا لا توجد `null` في Rust، وكيف يحل `Option<T>` محلها.
- كيف يمثل `Result<T, E>` النجاح أو الفشل.
- كيف ينقل عامل `?` الأخطاء إلى الأعلى، ومتى يكون `unwrap` و`expect` مقبولين.

## لا توجد null

تسمح لغات كثيرة بأن تكون أي قيمة `null`، ثم تنهار عندما تستخدمها بالخطأ. Rust ليس فيها null. عندما قد تكون القيمة غائبة، يعلن النوع ذلك:

```rust,snippet
enum Option<T> {
    Some(T),
    None,
}
```

`Option` تعداد قياسي رأيته من قبل. `Some(5)` تحمل قيمة، و`None` تعني أنه لا يوجد شيء. لأن النوع هو `Option<i32>` وليس `i32`، لا يمكنك استخدامه كرقم قبل أن تعالج حالة `None`.

```rust
fn find_age(name: &str) -> Option<u32> {
    match name {
        "Ada" => Some(36),
        "Linus" => Some(55),
        _ => None,
    }
}

fn main() {
    match find_age("Ada") {
        Some(age) => println!("Ada is {age}"),
        None => println!("unknown person"),
    }
}
```

دوال مفيدة على `Option`:

| الدالة | وظيفتها |
| --- | --- |
| `unwrap_or(default)` | تُرجع القيمة، أو `default` |
| `map(f)` | تحوّل القيمة إذا كانت موجودة |
| `is_some()` / `is_none()` | تتحقق أي متغير هو |
| `ok_or(err)` | تحوّل `None` إلى `Err(err)` |

```rust
fn main() {
    let name: Option<&str> = None;
    let shown = name.unwrap_or("guest");
    println!("hello {shown}");

    let doubled = Some(4).map(|n| n * 2);
    println!("{doubled:?}");
}
```

## Result: نجاح أو فشل

العمليات التي قد تفشل تُرجع `Result<T, E>`:

```rust,snippet
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

الدالة القياسية `"42".parse::<i32>()` تُرجع `Result`، لأن النص قد لا يكون رقماً:

```rust
fn main() {
    match "42".parse::<i32>() {
        Ok(n) => println!("number {n}"),
        Err(e) => println!("error: {e}"),
    }

    match "forty-two".parse::<i32>() {
        Ok(n) => println!("number {n}"),
        Err(e) => println!("error: {e}"),
    }
}
```

## عامل `?`

معالجة كل خطأ بـ `match` تصبح طويلة. يقول عامل `?`: "إذا كانت هذه القيمة `Err` فأرجعها من الدالة الحالية؛ وإذا كانت `Ok` فأعطني القيمة."

```rust
use std::num::ParseIntError;

fn parse_pair(a: &str, b: &str) -> Result<i32, ParseIntError> {
    let x = a.parse::<i32>()?;
    let y = b.parse::<i32>()?;
    Ok(x + y)
}

fn main() {
    println!("{:?}", parse_pair("2", "3"));
    println!("{:?}", parse_pair("2", "three"));
}
```

يعمل `?` فقط داخل دالة تُرجع `Result` (أو `Option` لقيم `Option`). ويمكن للدالة `main` نفسها أن تُرجع `Result`:

```rust
use std::num::ParseIntError;

fn main() -> Result<(), ParseIntError> {
    let n: i32 = "10".parse()?;
    println!("n = {n}");
    Ok(())
}
```

## تعريف أخطائك الخاصة

في التطبيقات الحقيقية، عرّف تعداداً للأخطاء التي قد ينتجها كودك. نفّذ `Display` (نص مقروء للإنسان) حتى تستطيع طباعته:

```rust
use std::fmt;

#[derive(Debug)]
enum SignupError {
    EmptyName,
    InvalidAge(i32),
}

impl fmt::Display for SignupError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            SignupError::EmptyName => write!(f, "name cannot be empty"),
            SignupError::InvalidAge(age) => write!(f, "age {age} is not allowed"),
        }
    }
}

fn validate(name: &str, age: i32) -> Result<(), SignupError> {
    if name.is_empty() {
        return Err(SignupError::EmptyName);
    }
    if !(13..=120).contains(&age) {
        return Err(SignupError::InvalidAge(age));
    }
    Ok(())
}

fn main() {
    match validate("", 20) {
        Ok(()) => println!("welcome"),
        Err(e) => println!("error: {e}"),
    }
    if let Err(e) = validate("Ada", 7) {
        println!("error: {e}");
    }
}
```

في الكود الإنتاجي يستخدم كثير من المطورين مكتبة `thiserror` لكتابة هذا الكود المتكرر عنهم. مشروع Laravel for Rust الأساسي يستخدمها أيضاً (انظر `Cargo.toml`).

## `unwrap` و`expect`

تُرجع `unwrap()` القيمة، أو **تتوقف (panic)** وتُسقط البرنامج إذا كانت `None` أو `Err`. أما `expect("message")` فتفعل الشيء نفسه مع رسالة:

```rust
fn main() {
    let port: u16 = "8080".parse().expect("PORT must be a number");
    println!("port {port}");
}
```

استخدمهما عندما يكون الفشل خللاً لا يمكن التعافي منه، أو في الاختبارات والأمثلة. وفي معالجة الطلبات وفي كود المكتبات، فضّل `?` والأخطاء المناسبة. لا ينبغي أن يكون الـ panic في خادم ويب الطريقة العادية للإبلاغ عن مدخلات خاطئة.

## جرّب بنفسك

1. اكتب `fn divide(a: f64, b: f64) -> Option<f64>` تُرجع `None` عندما يكون `b` صفراً.
2. اكتب `fn parse_price(text: &str) -> Result<f64, std::num::ParseFloatError>` واستخدم `?`.
3. عرّف تعداد `ConfigError` بمتغيرين `Missing(String)` و`Invalid(String)`، ونفّذ `Display`، واستخدمه في دالة تقرأ قيمة من قائمة أزواج مفتاح-قيمة.

## نقطة تحقق

1. ما المشكلة التي يحلها `Option` وتسببها `null` في لغات أخرى؟
2. ماذا يفعل `?` عندما يصادف `Err`؟
3. متى يكون `unwrap` مقبولاً، ومتى يكون خياراً سيئاً؟

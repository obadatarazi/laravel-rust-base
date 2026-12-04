# الفصل 4: الهياكل (Structs) والتعدادات (Enums) ومطابقة الأنماط

## ستتعلم

- كيف تجمع البيانات المرتبطة في `struct`، وتضيف السلوك بـ `impl`.
- كيف يمثل `enum` حالة "واحدة من عدة احتمالات"، وكيف يحمل كل متغير بيانات خاصة به.
- كيف يقرأ `match` و`if let` تلك القيم بأمان.

## الهياكل (Structs)

**الهيكل (struct)** يجمع حقولاً مسماة:

```rust
struct User {
    name: String,
    email: String,
    active: bool,
}

fn main() {
    let user = User {
        name: String::from("Ada"),
        email: String::from("ada@example.com"),
        active: true,
    };
    println!("{} <{}>", user.name, user.email);
}
```

كل حقل يحتاج قيمة، وكل حقل خاص بالوحدة (module) افتراضياً (يشرح الفصل 9 الخصوصية). تُقرأ الحقول بالنقطة.

لتغيير حقل، يجب أن يكون الهيكل كله `mut`:

```rust
struct Counter {
    value: u32,
}

fn main() {
    let mut counter = Counter { value: 0 };
    counter.value += 1;
    println!("{}", counter.value);
}
```

### الدوال المرتبطة بالنوع (Methods) مع `impl`

يوضع السلوك في كتلة `impl`. **الدالة الملحقة (method)** تأخذ `self` معاملاً أول. أما **الدالة المرتبطة (associated function)** فلا تأخذه، وتُستدعى بـ `::`. الاسم المعتاد للدالة المُنشئة هو `new`:

```rust
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn new(width: u32, height: u32) -> Self {
        Self { width, height }
    }

    fn area(&self) -> u32 {
        self.width * self.height
    }

    fn make_square(&mut self) {
        self.height = self.width;
    }
}

fn main() {
    let mut shape = Rectangle::new(3, 4);
    println!("area = {}", shape.area());
    shape.make_square();
    println!("square area = {}", shape.area());
}
```

- `&self` يستعير القيمة للقراءة.
- `&mut self` يستعيرها للتعديل (الفصل 3).
- `Self` تعني "هذا النوع"، وتوفر إعادة كتابة الاسم.

عندما يكون اسم الحقل مطابقاً لاسم المتغير، يمكن اختصاره: `Self { width, height }` تعني `Self { width: width, height: height }`.

### طباعة الهياكل بـ `derive`

لا تطبع Rust الهيكل تلقائياً. اطلب الصيغة التصحيحية بـ `#[derive(Debug)]`:

```rust
#[derive(Debug)]
struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let p = Point { x: 1, y: -2 };
    println!("{p:?}");
    println!("{p:#?}");
}
```

`{p:#?}` يطبعه على عدة أسطر، وهو أسهل قراءةً.

## التعدادات (Enums)

**التعداد (enum)** يقول: القيمة هي *واحدة* من هذه المتغيرات (variants). كل متغير قد يحمل بياناته الخاصة:

```rust
enum Shape {
    Circle(f64),
    Rectangle { width: f64, height: f64 },
    Dot,
}
```

- `Circle(f64)` يحمل رقماً واحداً، هو نصف القطر.
- `Rectangle { ... }` يحمل حقولاً مسماة.
- `Dot` لا يحمل شيئاً.

التعدادات هي طريقة Rust للتعبير عن "هذا أو ذاك" دون `null` أو أرقام سحرية.

## مطابقة الأنماط مع `match`

يقارن `match` القيمة بالأنماط (patterns)، وينفذ الفرع المناسب:

```rust
enum Shape {
    Circle(f64),
    Rectangle { width: f64, height: f64 },
    Dot,
}

fn area(shape: &Shape) -> f64 {
    match shape {
        Shape::Circle(radius) => std::f64::consts::PI * radius * radius,
        Shape::Rectangle { width, height } => width * height,
        Shape::Dot => 0.0,
    }
}

fn main() {
    let shapes = [
        Shape::Circle(1.0),
        Shape::Rectangle { width: 2.0, height: 3.0 },
        Shape::Dot,
    ];
    for shape in &shapes {
        println!("{:.2}", area(shape));
    }
}
```

القاعدة الأساسية: **يجب أن يكون `match` شاملاً (exhaustive)**. كل متغير ممكن يجب أن يُعالَج. إذا أضفت `Triangle` إلى التعداد، فسيشير المترجم إلى كل `match` يحتاج إلى تحديث. هذه من أفضل ميزات الأمان في Rust.

نسيان متغير خطأ:

```rust,fails
enum Light {
    Red,
    Yellow,
    Green,
}

fn action(light: Light) -> &'static str {
    match light {
        Light::Red => "stop",
        Light::Green => "go",
    }
}

fn main() {
    println!("{}", action(Light::Yellow));
}
```

يُبلغ الخطأ عن النمط الناقص `Light::Yellow`.

استخدم `_` لمطابقة كل ما تبقى، عندما يكون ذلك فعلاً ما تريده:

```rust
fn main() {
    let code = 404;
    let message = match code {
        200 => "ok",
        404 => "not found",
        _ => "something else",
    };
    println!("{message}");
}
```

### `if let` لحالة واحدة

عندما تهتم بمتغير واحد فقط، يكون `if let` أقصر:

```rust
fn main() {
    let maybe_number: Option<i32> = Some(7);

    if let Some(n) = maybe_number {
        println!("got {n}");
    }
}
```

`Option` تعداد من المكتبة القياسية. يشرحه الفصل 5 بعمق.

## تفكيك القيم (Destructuring)

تستخدم الأنماط أيضاً لتفكيك القيم. يعمل هذا مع الهياكل والمجموعات والمصفوفات:

```rust
struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let Point { x, y } = Point { x: 3, y: 9 };
    println!("x={x}, y={y}");

    let (a, b) = (1, 2);
    println!("a={a}, b={b}");
}
```

## جرّب بنفسك

1. أنشئ `struct Book { title: String, pages: u32 }` مع دالة ملحقة `is_long(&self) -> bool` تُرجع `true` عندما تزيد الصفحات على 300.
2. أنشئ `enum Payment { Cash, Card { last4: String }, Crypto(String) }` واكتب دالة تُرجع وصفاً نصياً لكل متغير باستخدام `match`.
3. أضف متغيراً جديداً إلى التعداد، وانظر أي `match` يشكو منه المترجم.

## نقطة تحقق

1. ما الفرق بين الدالة الملحقة (method) والدالة المرتبطة (associated function)؟
2. لماذا يجب أن يغطي `match` كل المتغيرات؟
3. متى تختار `if let` بدلاً من `match`؟

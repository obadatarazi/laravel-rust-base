# الفصل 7: السمات (Traits) والأنواع العامة (Generics)

## ستتعلم

- كيف تصف **السمة (trait)** سلوكاً مشتركاً، شبيهاً بالواجهة (interface).
- كيف تكتب **الأنواع العامة (generics)** دالة واحدة تعمل مع أنواع كثيرة.
- كيف تُبقي قيود السمات (`T: Trait`) الكود العام آمناً.

## السمات: سلوك مشترك

تسرد السمة الدوال التي يجب أن يوفرها النوع:

```rust
trait Greet {
    fn name(&self) -> String;

    fn greeting(&self) -> String {
        format!("Hello, {}!", self.name())
    }
}

struct Person {
    first: String,
}

impl Greet for Person {
    fn name(&self) -> String {
        self.first.clone()
    }
}

fn main() {
    let p = Person { first: String::from("Ada") };
    println!("{}", p.greeting());
}
```

- `name` بلا جسم: يجب أن يكتبه كل نوع.
- `greeting` لها **جسم افتراضي**، يستخدمه الأنواع كما هو أو تعيد تعريفه.

## سمات تستخدمها بالفعل

تظهر سمات قياسية كثيرة في كل مكان:

| السمة | ما تمنحه | مثال |
| --- | --- | --- |
| `Debug` | الطباعة بـ `{:?}` | `#[derive(Debug)]` |
| `Clone` | الدالة `.clone()` | `#[derive(Clone)]` |
| `PartialEq` | المقارنة بـ `==` و`!=` | `#[derive(PartialEq)]` |
| `Display` | الطباعة بـ `{}` | تُنفَّذ يدوياً (الفصل 5) |
| `Default` | `T::default()` | `#[derive(Default)]` |

يكتب `#[derive(...)]` التنفيذ نيابةً عنك عندما تدعم الحقول ذلك.

```rust
#[derive(Debug, Clone, PartialEq, Default)]
struct Settings {
    dark_mode: bool,
    font_size: u32,
}

fn main() {
    let a = Settings::default();
    let b = a.clone();
    println!("{:?} equal = {}", a, a == b);
}
```

## الأنواع العامة (Generics)

**الدالة العامة** تعمل مع أي نوع، وتُكتب بمعامل نائب بين علامتي `<` و`>`:

```rust
fn first<T>(items: &[T]) -> Option<&T> {
    items.first()
}

fn main() {
    println!("{:?}", first(&[10, 20]));
    println!("{:?}", first(&["a", "b"]));
}
```

يُنشئ المترجم نسخة مخصصة لكل نوع تستخدمه. هذا يسمى **monomorphisation**، ولا يكلّف أي سرعة وقت التشغيل.

### قيود السمات (Trait bounds)

الدالة العامة التي تفعل شيئاً بـ `T` تحتاج قيداً يخبر المترجم بما يستطيع `T` فعله:

```rust
use std::fmt::Display;

fn show_all<T: Display>(items: &[T]) {
    for item in items {
        println!("- {item}");
    }
}

fn main() {
    show_all(&["apples", "pears"]);
    show_all(&[1, 2, 3]);
}
```

بدون `T: Display` سيرفض المترجم `{item}`، لأنه لا يفترض أن كل نوع يمكن طباعته.

تستخدم القيود أكثر من سمة بالعلامة `+`. وتجعل جملة `where` التوقيعات الطويلة مقروءة:

```rust
use std::fmt::{Debug, Display};

fn describe<T>(value: T) -> String
where
    T: Debug + Display,
{
    format!("{value} / {value:?}")
}

fn main() {
    println!("{}", describe(42));
}
```

### استخدام قيد بطريقة خاطئة

```rust,fails
fn largest<T>(items: &[T]) -> &T {
    let mut best = &items[0];
    for item in items {
        if item > best {
            best = item;
        }
    }
    best
}

fn main() {
    println!("{}", largest(&[3, 9, 4]));
}
```

يقول المترجم إن المعامل `>` لا يمكن تطبيقه على `&T`، لأنه لا يعرف أن `T` قابل للمقارنة. أضف القيد `T: PartialOrd` فيعمل الكود:

```rust
fn largest<T: PartialOrd>(items: &[T]) -> &T {
    let mut best = &items[0];
    for item in items {
        if item > best {
            best = item;
        }
    }
    best
}

fn main() {
    println!("{}", largest(&[3, 9, 4]));
}
```

## `impl Trait` و`dyn Trait`

عندما تحتاج فقط إلى "شيء يطبّق هذه السمة"، اكتب `impl Trait` في المعاملات:

```rust
trait Speak {
    fn speak(&self) -> &'static str;
}

struct Dog;
struct Cat;

impl Speak for Dog {
    fn speak(&self) -> &'static str { "Woof" }
}
impl Speak for Cat {
    fn speak(&self) -> &'static str { "Meow" }
}

fn talk(animal: &impl Speak) {
    println!("{}", animal.speak());
}

fn main() {
    talk(&Dog);
    talk(&Cat);
}
```

لتخزين أنواع *مختلفة* معاً، استخدم **كائن السمة (trait object)** `Box<dyn Trait>`، الذي يحدد الدالة وقت التشغيل:

```rust
trait Speak {
    fn speak(&self) -> &'static str;
}

struct Dog;
struct Cat;

impl Speak for Dog {
    fn speak(&self) -> &'static str { "Woof" }
}
impl Speak for Cat {
    fn speak(&self) -> &'static str { "Meow" }
}

fn main() {
    let animals: Vec<Box<dyn Speak>> = vec![Box::new(Dog), Box::new(Cat)];
    for animal in &animals {
        println!("{}", animal.speak());
    }
}
```

`impl Trait` أسرع ويُحسم وقت الترجمة. أما `dyn Trait` فأكثر مرونة مقابل إضافة مستوى إشارة واحد. ابدأ بـ `impl Trait`.

## جرّب بنفسك

1. اكتب سمة `Area` بدالة `fn area(&self) -> f64`. نفّذها لهيكلين، واكتب `fn print_area(shape: &impl Area)`.
2. اكتب `fn print_all<T: Debug>(items: &[T])` واستدعها بأرقام ونصوص.
3. ضع `Box<dyn Area>` لكل شكل في `Vec` واحد، واجمع مساحاتها.

## نقطة تحقق

1. ما الفرق بين السمة والنوع العام؟
2. لماذا يظهر `T: Display` في القيد؟
3. متى تختار `dyn Trait` بدلاً من `impl Trait`؟

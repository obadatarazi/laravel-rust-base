<!-- Built from 22 chapter files. Edit the sources, then rebuild. -->

# من الصفر إلى الاحتراف: Rust و Laravel for Rust

## كيف يعمل هذا الكتاب

يأخذك هذا الكتاب من أول سطر تكتبه في Rust حتى بناء واجهة برمجية (API) حقيقية ومختبرة باستخدام Laravel for Rust. كُتب لمن قد لا يكون قد برمج من قبل، ويزداد الصعوبة تدريجياً فصلاً بعد فصل.

ينقسم الكتاب إلى جزأين:

- **الجزء الأول: Rust** (الفصول من 1 إلى 10). اللغة نفسها: المتغيرات (variables)، والملكية (ownership)، والأنواع (types)، والأخطاء، والسمات (traits)، والمُكرِّرات (iterators)، والتزامن (concurrency) وغير المتزامن (async). لا يعتمد أي شيء هنا على إطار عمل ويب.
- **الجزء الثاني: Laravel for Rust** (الفصول من 11 إلى 19). إطار عمل كامل مبني على Axum وTokio. يوفر التوجيه (routing)، والتحقق من المدخلات (validation)، وطبقة ORM، والترحيلات (migrations)، والطوابير (queues)، والاختبار، ومولّد توثيق OpenAPI، بأسلوب Laravel في PHP ولكن مع أنواع Rust.

كل فصل يتبع الهيكل نفسه:

1. **ستتعلم**: قائمة قصيرة بالأهداف.
2. **الشرح**: أولاً بلغة بسيطة، ثم الكود.
3. **جرّب بنفسك**: تمرين صغير تنفذه على جهازك.
4. **نقطة تحقق (Checkpoint)**: ثلاثة أسئلة. إذا استطعت الإجابة عنها، فانتقل إلى الفصل التالي.

## ألوان الأوامر

كل أمر في هذا الكتاب ملوّن بالطريقة نفسها، حتى تعرف من النظرة الأولى ماذا يفعل:

{{legend}}

اسم الأمر (`cargo` و`rustc` و`rustup` و`laravel`) دائماً بلون أزرق مخضر. وكلمة الفعل بعده لها لون خاص: الإنشاء أخضر، والحذف أحمر، والتشغيل أزرق، والاختبار بنفسجي، والبناء كهرماني.

## ما الذي تحتاجه

- جهاز به طرفية (terminal) على macOS أو Linux أو Windows.
- حوالي 4 غيغابايت من المساحة الحرة لتثبيت Rust والأدوات.
- صبر. تطلب Rust الدقة، ورسائل المترجم (compiler) هي معلمك. اقرأها بعناية.

لا يُفترض أي معرفة سابقة بـ Rust أو Laravel. تفيد بعض خبرة البرمجة، لكنها ليست شرطاً.

## كيف يتم التحقق من الكود

تُترجم تلقائياً كل برامج Rust الكاملة في الجزء الأول عند بناء الكتاب. تُوسم كتل الكود كما يلي:

| الوسم (النص بعد الأقواس الثلاثة الأولى) | المعنى |
| --- | --- |
| `rust` | برنامج كامل. يجب أن يُترجم ويعمل. |
| `rust,fails` | خطأ مقصود. يجب أن يفشل في الترجمة، والفصل يشرح السبب. |
| `rust,snippet` | مقطع جزئي. للقراءة فقط، ولا يُترجم وحده. |
| `rust,laravel` | كود Laravel for Rust مأخوذ من توثيق الإطار أو من مشروع المثال. اقرأه مقارنةً بالكود الأصلي في المشروع. |

الجزء الثاني يتعلق بإطار عمل يحتاج إلى مشروع خاص ليعمل. كتل `rust,laravel` فيه كود مرجعي مأخوذ من توثيق الإطار ومن هذا المشروع، ولا يترجمها مدقق هذا الكتاب. بوابة المشروع الخاصة، `scripts/check.sh`، تختبر الكود الحقيقي، فاستخدمها للتأكد من عملك.

## القاعدة الوحيدة

**اكتب الكود بيدك.** النسخ أسرع، لكن أخطاء المترجم التي تسببها أثناء الكتابة هي ما تتعلم منه. اكسر الكود عمداً، واقرأ الخطأ، ثم أصلحه.

## خريطة الطريق

| الجزء | الفصول | النتيجة |
| --- | --- | --- |
| I. Rust | 1 إلى 10 | تستطيع كتابة برنامج Rust منظم ومختبر، يتعامل مع الأخطاء ويشغّل أعمالاً متزامنة. |
| II. Laravel for Rust | 11 إلى 19 | تستطيع بناء مورد API واختباره وتوثيقه، ثم تجهيزه للإنتاج. |
| الملحق | A | ورقة مرجعية سريعة وقاموس تحتفظ بهما. |

لنبدأ بالأدوات.

---

# الفصل 1: التثبيت و"Hello, World"

## ستتعلم

- كيف تثبّت Rust باستخدام `rustup`.
- كيف ينشئ Cargo، أداة البناء وإدارة الحزم في Rust، المشاريع ويشغّلها.
- تركيب برنامج Rust: `fn main`، و`println!`، والتعليقات.

## تثبيت Rust

يُثبَّت Rust باستخدام **rustup**، وهو المثبّت الرسمي. على macOS أو Linux، افتح الطرفية ونفّذ الأمر الموجود في [rustup.rs](https://rustup.rs). على Windows، حمّل المثبّت من الموقع نفسه.

تحقق من نجاح التثبيت:

```bash
rustc --version
cargo --version
```

- `rustc` هو **المترجم (compiler)**. يحوّل كود المصدر إلى برنامج قابل للتشغيل.
- `cargo` هو **أداة البناء (build tool)**. ينشئ المشاريع، ويحمّل المكتبات (تسمى *crates*)، ويترجم، ويشغّل الاختبارات وغير ذلك. ستستخدمه كل يوم تقريباً.

لتحديث Rust لاحقاً، نفّذ `rustup update`.

## مشروعك الأول

```bash
cargo new hello
cd hello
cargo run
```

ينشئ Cargo مجلداً اسمه `hello` بهذا الشكل:

```text
hello/
├── Cargo.toml     project settings and dependencies
└── src/
    └── main.rs    your code
```

يترجم `cargo run` المشروع ويشغّله. ستشاهد الرسالة `Hello, world!`.

## تشريح البرنامج

افتح `src/main.rs`:

```rust
fn main() {
    println!("Hello, world!");
}
```

لنقرأه سطراً سطراً:

- `fn` يعلن **دالة (function)**. يبدأ كل برنامج Rust تنفيذه من الدالة المسماة `main`.
- `main` هو اسم الدالة. الأقواس الفارغة `()` تعني أنها لا تأخذ مدخلات.
- `{ ... }` هو **جسم الدالة (body)**: الكود الذي يُنفَّذ بالترتيب.
- `println!` **ماكرو (macro)** (علامة `!` تدل على ذلك). يطبع النص ويضيف سطراً جديداً. الماكرو يشبه الدالة لكنه يكتب كوداً نيابةً عنك وقت الترجمة.
- `"Hello, world!"` هو **نص حرفي (string literal)**: نص بين علامتي اقتباس مزدوجتين.
- `;` ينهي العبارة (statement). نسيانه من أكثر أخطاء المبتدئين شيوعاً.

### التعليقات

كل ما يأتي بعد `//` في السطر هو تعليق يتجاهله المترجم:

```rust
fn main() {
    // هذا السطر تعليق.
    println!("Hello, world!"); // وكذلك هذا.
}
```

استخدم التعليقات لشرح *لماذا* يُفعل شيء ما، لا لتكرار ما يقوله الكود أصلاً.

### طباعة القيم

الأقواس المعقوفة `{}` داخل النص هي أماكن لوضع القيم:

```rust
fn main() {
    let language = "Rust";
    let year = 2015;
    println!("{} was released in {}.", language, year);
    println!("Inline: {language} is fun.");
}
```

`let` ينشئ متغيراً. ستتعلم كل شيء عن المتغيرات في الفصل التالي.

للتصحيح (debugging)، يطبع `{:?}` القيمة بصيغتها التصحيحية:

```rust
fn main() {
    let numbers = [1, 2, 3];
    println!("{:?}", numbers);
}
```

هذا يطبع `[1, 2, 3]`.

## فهم المترجم

Rust صارم في المترجم. لنرتكب خطأً متعمداً: احذف علامة الاقتباس الإغلاقية من النص.

```rust,fails
fn main() {
    println!("Hello, world!);
}
```

يبلغ المترجم عن خطأ في نص غير مغلق. اقرأ الرسالة بعناية: تعرض السطر، وتشير إلى المشكلة، وغالباً تقترح الحل. تعلّم قراءة هذه الرسائل هو أنفع مهارة في Rust على الإطلاق.

## جرّب بنفسك

1. أنشئ مشروعاً اسمه `about-me`.
2. اطبع اسمك، وطعامك المفضل، وعدد اللغات التي تتحدثها، كل واحد في سطر.
3. اطبع سطراً واحداً باستخدام مكان وضع مسمّى (`{name}`) وسطراً آخر بمكان وضع بالترتيب (`{}`).
4. احذف فاصلة منقوطة عمداً واقرأ الخطأ.

## نقطة تحقق

1. ماذا يفعل `cargo run` ولا يفعله `rustc` وحده؟
2. ما الفرق بين `println!("{}", x)` و`println!("{:?}", x)`؟
3. لماذا يبدأ البرنامج تنفيذه من `main`؟

---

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

---

# الفصل 3: الملكية والاستعارة

هذا هو الفصل الذي يجعل Rust مختلفة. خذ وقتك معه. كل الفصول اللاحقة تعتمد عليه.

## ستتعلم

- قواعد الملكية (ownership) الثلاث.
- ما هو **النقل (move)**، ومتى ينسخ `clone` البيانات.
- كيف تتيح **المراجع (references)** (`&T` و`&mut T`) استخدام قيمة دون أخذها.
- ما هي **الشرائح (slices)**، ولماذا يُستخدم `&str` كثيراً.

## لماذا توجد الملكية

تخزّن البرامج البيانات في **الذاكرة (memory)**. هناك خطآن كلاسيكيان ينتجان عن سوء إدارة الذاكرة: تحريرها مرتين، أو قراءتها بعد تحريرها. تستخدم لغات مثل Java أو Python **جامع القمامة (garbage collector)** لتنظيف الذاكرة تلقائياً، وهذا يكلّف السرعة. أما C فتتركها لك، وهذا يكلّف الأمان.

تفعل Rust شيئاً ثالثاً. يتحقق المترجم، قبل تشغيل البرنامج، من أن كل قيمة تُحرَّر مرة واحدة فقط ولا تُستخدم بعد تحريرها. يفعل ذلك بثلاث قواعد بسيطة.

## القواعد الثلاث

1. لكل قيمة **مالك (owner)** واحد فقط.
2. عندما يخرج المالك من **نطاقه (scope)**، تُسقَط القيمة (**dropped**)، أي تُحرَّر ذاكرتها.
3. يمكن **نقل (move)** الملكية إلى مالك آخر.

### النطاق والإسقاط

**النطاق** هو الكود بين `{` و`}`:

```rust
fn main() {
    {
        let message = String::from("hello");
        println!("{message}");
    } // message is dropped here
    // message does not exist here
}
```

`String` نوع نص يخزّن بياناته في **الكومة (heap)**، وهي منطقة مرنة من الذاكرة. عندما يخرج `message` من نطاقه، تحرر Rust الذاكرة تلقائياً. لا تستدعي أنت أي دالة للتحرير.

## النقل (Move)

الجزء المفاجئ الآن:

```rust,fails
fn main() {
    let first = String::from("Rust");
    let second = first;

    println!("{first}");
}
```

يقول المترجم `borrow of moved value: first`. لماذا؟ لأن `let second = first;` **نقل** ملكية النص إلى `second`. لم يعد `first` يملك شيئاً، واستخدامه ممنوع.

النقل رخيص: تنسخ Rust المؤشر الصغير فقط، لا النص نفسه. إنها تنقل المسؤولية فقط.

### استخدم `clone` عندما تحتاج نسخة فعلاً

إذا أردت مالكين مستقلين، فأنشئ نسخة عميقة بـ `clone`:

```rust
fn main() {
    let first = String::from("Rust");
    let second = first.clone();

    println!("{first} and {second}");
}
```

قد يكون `clone` بطيئاً مع البيانات الكبيرة، فاستخدمه عن قصد لا بعادة.

### أنواع `Copy`

القيم البسيطة مثل الأعداد الصحيحة و`bool` و`char` و`f64` تنتمي إلى **`Copy`**. عند الإسناد تُنسخ، ويبقى الأصل صالحاً للاستخدام:

```rust
fn main() {
    let a = 42;
    let b = a;
    println!("{a} {b}");
}
```

قاعدة عملية: القيم التي تُخزَّن كاملة في المكدس (stack)، أي الصغيرة وذات الحجم الثابت، تكون `Copy`. أما `String` و`Vec` فليست كذلك.

## الدوال والملكية

تمرير قيمة إلى دالة ينقلها تماماً مثل `let`:

```rust,fails
fn consume(text: String) {
    println!("{text}");
}

fn main() {
    let name = String::from("Ada");
    consume(name);
    println!("{name}");
}
```

صارت الدالة تملك `text`، وتُسقَط عند انتهائها. غالباً لا تريد ذلك. القسم التالي يُظهر كيف تُعير القيمة بدلاً من ذلك.

## المراجع: الاستعارة (Borrowing)

**المرجع (reference)** يتيح استخدام قيمة دون امتلاكها. اكتب `&` لإنشائه:

```rust
fn length(text: &String) -> usize {
    text.len()
}

fn main() {
    let name = String::from("Ada");
    let size = length(&name);
    println!("{name} has {size} bytes");
}
```

`&name` **استعارة (borrow)**. تقرأ الدالة النص ثم تعيده. يبقى `name` هو المالك، ولا يُحرَّر شيء عندما تعود `length`.

### قاعدتا الاستعارة

في أي لحظة، لقيمة معينة، يمكن أن يكون لديك **إما**:

- عدد غير محدود من المراجع للقراءة (`&T`)، **أو**
- مرجع واحد فقط للتعديل (`&mut T`).

ولا يجتمعان أبداً. هذه القاعدة الواحدة تمنع سباقات البيانات (data races) وكثيراً من الأخطاء.

```rust
fn add_exclamation(text: &mut String) {
    text.push('!');
}

fn main() {
    let mut greeting = String::from("hello");
    add_exclamation(&mut greeting);
    println!("{greeting}");
}
```

يجب أن يُعلن المتغير بـ `mut` حتى يعمل `&mut`.

مخالفة القاعدة خطأ:

```rust,fails
fn main() {
    let mut data = String::from("hi");
    let reader = &data;
    let writer = &mut data;

    println!("{reader}");
    writer.push('!');
}
```

الخطأ: `cannot borrow data as mutable because it is also borrowed as immutable`. ما زال `reader` مستخدماً بعد ظهور `writer`، فتُكسر القواعد.

إذا لم يعد `reader` مستخدماً، تنتهي الاستعارة مبكراً. يسمى هذا *non-lexical lifetimes*، ويعني أن المترجم أقل صرامة مما قد تتخيل:

```rust
fn main() {
    let mut data = String::from("hi");
    let reader = &data;
    println!("{reader}");

    let writer = &mut data;
    writer.push('!');
    println!("{writer}");
}
```

## الشرائح (Slices)

**الشريحة (slice)** هي عرض مُستعار لجزء من مجموعة. `&str` شريحة نصية، و`&[T]` شريحة من القيم:

```rust
fn first_word(text: &str) -> &str {
    match text.find(' ') {
        Some(index) => &text[..index],
        None => text,
    }
}

fn main() {
    let sentence = String::from("hello brave world");
    let word = first_word(&sentence);
    println!("first word: {word}");
}
```

تقبل `first_word` النوع `&str`، فتعمل مع `String` (عبر `&sentence`) ومع نص حرفي مثل `"hi there"`. فضّل `&str` و`&[T]` في معاملات الدوال: فهي تقبل مدخلات أكثر.

يمكن جمع الأعداد في شريحة بالطريقة نفسها:

```rust
fn total(values: &[i32]) -> i32 {
    let mut sum = 0;
    for value in values {
        sum += value;
    }
    sum
}

fn main() {
    let numbers = vec![4, 8, 15];
    println!("total = {}", total(&numbers));
}
```

`vec!` ينشئ قائمة قابلة للنمو. يغطي الفصل 6 ذلك.

## أخطاء شائعة

| العَرَض | السبب | الحل |
| --- | --- | --- |
| `use of moved value` | استخدمت قيمة بعد نقلها | استعِرها بـ `&`، أو استخدم `clone` عندما تحتاج مالكين فعلاً |
| `cannot borrow as mutable` | المتغير ليس `mut` | صرّح به مع `mut` |
| `cannot borrow as mutable because it is also borrowed as immutable` | استعارتان متعارضتان تتداخلان | أنهِ استخدام الاستعارة الأولى قبل أخذ الثانية |

## جرّب بنفسك

1. اكتب `fn shout(text: &str) -> String` تُرجع النص بأحرف كبيرة. استدعها مرتين على `String` نفسه.
2. اكتب `fn push_user(list: &mut Vec<String>, name: &str)` واستدعها من `main`.
3. أعد إنتاج خطأ `use of moved value`، ثم أصلحه بطريقتين مختلفتين.

## نقطة تحقق

1. اذكر قواعد الملكية الثلاث.
2. لماذا يمكنك استخدام `i32` بعد إسناده لمتغير آخر، ولكن لا يمكنك استخدام `String`؟
3. لماذا لا يمكن أن يكون هناك `&mut` و`&` للقيمة نفسها في الوقت نفسه؟

---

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

---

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

---

# الفصل 6: المجموعات والنصوص

## ستتعلم

- كيف يخزّن `Vec<T>` قائمة قابلة للنمو، وكيف تقرأ عناصرها بأمان.
- كيف يخزّن `HashMap<K, V>` أزواج المفتاح والقيمة.
- لماذا `String` و`&str` مختلفان، وكيف تعمل مع النصوص.

## Vec: قائمة قابلة للنمو

يخزّن `Vec<T>` (يُنطق "فيكتور") قيماً من نوع واحد في قائمة تكبر:

```rust
fn main() {
    let mut scores: Vec<u32> = Vec::new();
    scores.push(90);
    scores.push(75);
    scores.push(88);

    let same_idea: Vec<u32> = vec![90, 75, 88];

    println!("count: {}", scores.len());
    println!("same: {}", scores == same_idea);
}
```

`vec![...]` اختصار لإنشاء `Vec` بقيم.

### القراءة بأمان

الوصول بـ `[]` إلى فهرس خارج النطاق يسبب panic. أما `get` فتُرجع `Option`:

```rust
fn main() {
    let scores = vec![90, 75, 88];

    match scores.get(10) {
        Some(score) => println!("score {score}"),
        None => println!("no score at index 10"),
    }

    if let Some(first) = scores.first() {
        println!("first: {first}");
    }
}
```

### التكرار

```rust
fn main() {
    let mut names = vec!["Ada", "Linus"];
    names.push("Grace");

    for name in &names {
        println!("hello {name}");
    }

    for name in names.iter_mut() {
        *name = "friend";
    }
    println!("{names:?}");
}
```

`&names` يستعير القائمة للقراءة. أما `iter_mut` فيستعير كل عنصر للتعديل. النجمة `*` تُلغي الاستعارة حتى تستطيع الإسناد عبرها. يشرح الفصل 8 المُكرِّرات بعمق.

حذف عنصر يُرجعه: `names.pop()` يحذف الأخير، و`names.remove(index)` يحذف عنصراً تختاره.

## HashMap: مفاتيح وقيم

يجد `HashMap` القيم بسرعة عبر المفتاح. يوجد في `std::collections`:

```rust
use std::collections::HashMap;

fn main() {
    let mut stock: HashMap<String, u32> = HashMap::new();

    stock.insert(String::from("apple"), 5);
    stock.insert(String::from("pear"), 2);

    let apples = stock.get("apple");
    println!("apples: {apples:?}");

    *stock.entry(String::from("pear")).or_insert(0) += 10;
    println!("pears: {}", stock["pear"]);
}
```

`entry(key).or_insert(default)` هي الطريقة الاصطلاحية لـ"أضف إذا كان مفقوداً، ثم حدّث". تظهر باستمرار في الكود الحقيقي.

عدّ الكلمات مثال كلاسيكي:

```rust
use std::collections::HashMap;

fn main() {
    let text = "the cat and the hat";
    let mut counts: HashMap<&str, u32> = HashMap::new();

    for word in text.split_whitespace() {
        *counts.entry(word).or_insert(0) += 1;
    }

    println!("the: {}", counts["the"]);
}
```

## String و&str

في Rust نوعان للنصوص، والفرق بينهما مهم:

| النوع | مملوك؟ | مكانه | الاستخدام المعتاد |
| --- | --- | --- | --- |
| `String` | نعم | الكومة، قابل للنمو | نص تبنيه أو تخزّنه |
| `&str` | لا (مُستعار) | أي مكان | نص تقرؤه فقط، بما في ذلك النصوص الحرفية |

```rust
fn main() {
    let literal: &str = "hello";          // borrowed, fixed
    let mut owned = String::from(literal); // owned, can grow
    owned.push_str(", world");
    println!("{owned}");
}
```

حوّل باستخدام `String::from` أو `.to_string()`، وارجع بـ `&owned` أو `owned.as_str()`.

استخدم `&str` في معاملات الدوال حتى يستطيع المستدعي تمرير أي من النوعين.

### بناء النصوص

تبني `format!` كائن `String` دون طباعته:

```rust
fn main() {
    let first = "Ada";
    let last = "Lovelace";
    let full = format!("{first} {last}");
    println!("{full} has {} characters", full.len());
}
```

### الحروف ليست بايتات

تعدّ `len()` **البايتات** لا الحروف. العربية والرموز التعبيرية تستخدم عدة بايتات لكل حرف. للمرور على الحروف استخدم `chars()`:

```rust
fn main() {
    let word = "مرحبا";
    println!("bytes: {}", word.len());
    println!("characters: {}", word.chars().count());

    for ch in "🦀 Rust".chars() {
        print!("[{ch}]");
    }
    println!();
}
```

تقسيم النص عند فهرس بايت يقسم حرفاً يسبب panic، لذلك فضّل `chars()` في العمل على مستوى الحروف.

## جرّب بنفسك

1. خزّن خمسة أعداد في `Vec`، ثم اطبع الأكبر دون ترتيب (تلميح: كرّر وقارن، أو استخدم `iter().max()`).
2. ابنِ `HashMap<String, Vec<String>>` يجمع الأسماء حسب حرفها الأول.
3. عُدّ الحروف والبايتات في اسمك، بما فيها أي حروف غير إنجليزية.

## نقطة تحقق

1. لماذا يُرجع `get` قيمة `Option` بينما `[]` يسبب panic؟
2. ما الفرق بين `String` و`&str`، وأيهما يكون عادةً نوع معامل الدالة؟
3. ماذا يفعل `*counts.entry(word).or_insert(0) += 1` في سطر واحد؟

---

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

---

# الفصل 8: الإغلاقات (Closures) والمُكرِّرات (Iterators)

## ستتعلم

- كيف أن **الإغلاق (closure)** دالة صغيرة بلا اسم، يمكنها التقاط المتغيرات.
- كيف تعالج **المُكرِّرات (iterators)** سلسلة خطوة بخطوة، بشكل كسول (lazy).
- كيف تتكامل `map` و`filter` و`fold` و`collect` في سلاسل واضحة.

## الإغلاقات (Closures)

يُكتب الإغلاق بالصيغة `|parameters| body`:

```rust
fn main() {
    let add_one = |x: i32| x + 1;
    println!("{}", add_one(4));
}
```

أنواع معاملات الإغلاق اختيارية عندما يستطيع المترجم استنتاجها. ويمكن للإغلاق أن يستخدم متغيرات من المكان الذي كُتب فيه، وهذا ما يسمى **الالتقاط (capturing)**:

```rust
fn main() {
    let bonus = 10;
    let with_bonus = |score: u32| score + bonus;
    println!("{}", with_bonus(75));
}
```

يمكن تمرير إغلاق إلى دالة. وتصف القيود العامة نوعه:

- `Fn` يقرأ القيم الملتقطة.
- `FnMut` يغيّرها.
- `FnOnce` يستهلكها، ولا يُستدعى إلا مرة واحدة.

```rust
fn apply_twice<F: Fn(i32) -> i32>(f: F, value: i32) -> i32 {
    f(f(value))
}

fn main() {
    println!("{}", apply_twice(|x| x * 3, 2));
}
```

استخدم `move` لأخذ ملكية القيم الملتقطة، وهو ضروري عندما يعيش الإغلاق أطول من النطاق الحالي، مثل داخل thread جديد (الفصل 10):

```rust
fn main() {
    let label = String::from("report");
    let show = move || println!("{label}");
    show();
}
```

## المُكرِّرات (Iterators)

**المُكرِّر (iterator)** ينتج سلسلة من القيم، واحدة تلو الأخرى. المُكرِّرات **كسولة (lazy)**: لا يحدث شيء حتى يستهلكها شيء ما.

```rust
fn main() {
    let numbers = vec![1, 2, 3];

    let mut it = numbers.iter();
    println!("{:?}", it.next());
    println!("{:?}", it.next());
}
```

تُرجع `next()` قيمة `Option<&T>`: `Some` لكل قيمة، ثم `None` عند النهاية.

حلقات `for` تستخدم المُكرِّرات داخلياً:

```rust
fn main() {
    let names = ["Ada", "Linus"];
    for name in names.iter() {
        println!("{name}");
    }
}
```

## المحوِّلات (Adapters) والمستهلكات (Consumers)

**المحوِّلات** تعدّل المُكرِّر وتُرجع مُكرِّراً جديداً. **المستهلكات** تنهيه وتُرجع نتيجة نهائية.

| النوع | الدالة | تفعل |
| --- | --- | --- |
| محوِّل | `map(f)` | تحوّل كل قيمة |
| محوِّل | `filter(p)` | تُبقي القيم التي يكون فيها `p` صحيحاً |
| محوِّل | `enumerate()` | تقرن كل قيمة بفهرسها |
| محوِّل | `take(n)` | تُبقي أول `n` قيمة |
| مستهلك | `collect()` | تجمع القيم في `Vec` أو `String` أو `HashMap` وغيرها |
| مستهلك | `sum()`، `count()`، `max()` | تلخّص القيم |
| مستهلك | `fold(init, f)` | تراكم قيمة واحدة |

هذه سلسلة نموذجية:

```rust
fn main() {
    let scores: Vec<u32> = vec![42, 77, 91, 58, 85];

    let passing: Vec<u32> = scores
        .iter()
        .filter(|&&s| s >= 60)
        .map(|s| s + 5)
        .collect();

    println!("{passing:?}");
}
```

يتلقى `filter` مرجعاً إلى مرجع، ولهذا النمط هو `|&&s|`. اقرأه كالتالي: "أزل المرجع مرتين لتحصل على الرقم".

الجمع والعد:

```rust
fn main() {
    let prices = [12.5, 3.0, 7.25];
    let total: f64 = prices.iter().sum();
    let expensive = prices.iter().filter(|p| **p > 5.0).count();

    println!("total = {total:.2}, expensive items = {expensive}");
}
```

التراكم بـ `fold`:

```rust
fn main() {
    let words = ["hello", "brave", "world"];
    let sentence = words.iter().fold(String::new(), |mut acc, word| {
        if !acc.is_empty() {
            acc.push(' ');
        }
        acc.push_str(word);
        acc
    });
    println!("{sentence}");
}
```

استخدم `enumerate` عندما تحتاج إلى المواضع:

```rust
fn main() {
    let steps = ["install", "configure", "deploy"];
    for (index, step) in steps.iter().enumerate() {
        println!("{}. {step}", index + 1);
    }
}
```

## لماذا المُكرِّرات بدلاً من الحلقات؟

يُترجم الاثنان إلى شيفرة آلة متشابهة جداً. تُفضَّل المُكرِّرات لأن:

- الغرض واضح في سلسلة واحدة (تصفية، تحويل، تجميع)؛
- لا يوجد فهرس يمكن أن تخطئ فيه؛
- يستطيع المترجم فحص الأنواع في كل خطوة.

اكتب حلقة عادية عندما تكون أوضح، مثلاً عندما تحدّث عدة متغيرات معاً.

## جرّب بنفسك

1. بالنظر إلى `let numbers = vec![3, 8, 1, 9, 4];`، أنتج `Vec` بمربعات الأعداد الزوجية.
2. بالنظر إلى `Vec<String>` من الأسماء، اجمع الأسماء التي يزيد طولها على 3 حروف في `Vec<&str>` جديد.
3. استخدم `fold` لإيجاد أطول كلمة في جملة.

## نقطة تحقق

1. ماذا تعني "كسولة (lazy)" بالنسبة للمُكرِّرات؟
2. ما الفرق بين المحوِّل والمستهلك؟
3. لماذا يحتاج `filter` غالباً إلى الأنماط `|&x|` أو `|&&x|`؟

---

# الفصل 9: أعمار المراجع (Lifetimes) والمؤشرات الذكية والوحدات والاختبارات

## ستتعلم

- ما هو **العمر (lifetime)**، ولماذا يطلب المترجم تحديده.
- المؤشرات الذكية `Box` و`Rc` و`RefCell`، ومتى تستخدم كلاً منها.
- كيف تقسم الكود إلى **وحدات (modules)**، وتستخدم **الحزم (crates)**، وتكتب **الاختبارات (tests)**.

## أعمار المراجع (Lifetimes)

يجب ألا يعيش المرجع أطول من القيمة التي يشير إليها. **العمر (lifetime)** هو مدة الكود التي يكون فيها المرجع صالحاً. في معظم الأحيان يحسبه المترجم بنفسه، وأحياناً يجب أن تسمّيه:

```rust,fails
fn longest(a: &str, b: &str) -> &str {
    if a.len() > b.len() { a } else { b }
}

fn main() {
    println!("{}", longest("hi", "there"));
}
```

يطلب المترجم محدِّد عمر، لأنه لا يستطيع معرفة هل تستعير النتيجة من `a` أم من `b`. سمِّ العمر `'a` لتقول: النتيجة لا تعيش أطول من أقصر المدخلات.

```rust
fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() > b.len() { a } else { b }
}

fn main() {
    let first = String::from("long string");
    let result;
    {
        let second = String::from("xyz");
        result = longest(first.as_str(), second.as_str());
        println!("inside: {result}");
    }
    println!("outside block, first is still valid: {first}");
}
```

الآن الخطأ الذي يمنعه العمر:

```rust,fails
fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() > b.len() { a } else { b }
}

fn main() {
    let first = String::from("long string");
    let result;
    {
        let second = String::from("xyz");
        result = longest(first.as_str(), second.as_str());
    }
    println!("{result}");
}
```

يُسقَط `second` في نهاية الكتلة الداخلية، لكن `result` قد ما زال يشير إليه. يرفض المترجم ذلك. في الممارسة، تُكتب الأعمار يدوياً نادراً: الحالات المعتادة هي الهياكل التي تحمل مراجع، والدوال التي تُرجع مراجع.

## المؤشرات الذكية (Smart pointers)

**المؤشر الذكي (smart pointer)** يملك بيانات في الكومة ويضيف سلوكاً. ثلاثة منها أهم من غيرها.

### `Box<T>`: مالك واحد على الكومة

يضع `Box` قيمة في الكومة. استخدمه للأنواع المتكررة ذاتياً، أو للقيم الكبيرة التي تريد نقلها بتكلفة قليلة:

```rust
enum List {
    Node(i32, Box<List>),
    Empty,
}

fn sum(list: &List) -> i32 {
    match list {
        List::Node(value, rest) => value + sum(rest),
        List::Empty => 0,
    }
}

fn main() {
    let list = List::Node(1, Box::new(List::Node(2, Box::new(List::Empty))));
    println!("sum = {}", sum(&list));
}
```

بدون `Box` ستكون مساحة `List` لا نهائية، وسيرفضها المترجم.

### `Rc<T>`: مالكون كثيرون في خيط واحد

يتيح `Rc` (عدّ المراجع) لعدة مالكين مشاركة قيمة. تُحرَّر القيمة عندما يُسقَط آخر مالك:

```rust
use std::rc::Rc;

fn main() {
    let shared = Rc::new(String::from("config"));
    let a = Rc::clone(&shared);
    let b = Rc::clone(&shared);

    println!("owners: {}", Rc::strong_count(&shared));
    println!("{a} {b}");
}
```

يزيد `Rc::clone` العدّاد، ولا ينسخ النص. استخدم `Arc` بدلاً منه عندما تتشارك الـ threads البيانات (الفصل 10).

### `RefCell<T>`: تغيير قيمة مشتركة

تُفحص قواعد الاستعارة في Rust وقت الترجمة. ينقل `RefCell` الفحص إلى وقت التشغيل، فتستطيع التعديل عبر مرجع مشترك. استخدمه بحذر، لأن المخالفة تسبب panic:

```rust
use std::cell::RefCell;

fn main() {
    let count = RefCell::new(0);
    *count.borrow_mut() += 1;
    *count.borrow_mut() += 1;
    println!("count = {}", count.borrow());
}
```

## الوحدات (Modules)

**الوحدة (module)** تجمع كوداً مرتبطاً. العناصر خاصة افتراضياً إلا إذا وُسمت بـ `pub`:

```rust
mod billing {
    pub struct Invoice {
        pub total: u32,
        paid: bool,
    }

    impl Invoice {
        pub fn new(total: u32) -> Self {
            Self { total, paid: false }
        }

        pub fn is_paid(&self) -> bool {
            self.paid
        }
    }
}

use billing::Invoice;

fn main() {
    let invoice = Invoice::new(120);
    println!("total {} paid {}", invoice.total, invoice.is_paid());
}
```

- `pub` يُظهر العنصر لكود خارج وحدته.
- `use` يُدخل مساراً إلى النطاق حتى لا تكرره.
- `paid` خاص، لذلك يجب أن يستخدم الكود الخارجي `is_paid()`. وهذا يحمي القيود الداخلية.

يمكن أن تعيش الوحدات في ملفات. يبحث `mod users;` في `main.rs` عن `src/users.rs` أو `src/users/mod.rs`. تستخدم مشاريع Laravel for Rust هذا في كل مكان (انظر الفصل 11).

## الحزم (Crates) وCargo

**الحزمة (crate)** وحدة ترجمة: ملف تنفيذي (`main.rs`) أو مكتبة (`lib.rs`). أما **الباقة (package)** فهي مجلد فيه `Cargo.toml` وحزمة واحدة أو أكثر.

أضف اعتمادية من سطر الأوامر:

```bash
cargo add serde --features derive
cargo add serde_json
```

يسجلها Cargo في `Cargo.toml` ويحمّلها. يثبّت `Cargo.lock` الإصدارات الدقيقة؛ أضفه إلى Git للتطبيقات.

## الاختبارات (Tests)

تأتي Rust باختبارات مدمجة. ضع اختبارات الوحدة في الملف نفسه، داخل وحدة `tests` موسومة بـ `#[cfg(test)]`:

```rust
fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn is_adult(age: u32) -> bool {
    age >= 18
}

fn main() {
    println!("{}", add(2, 2));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_numbers() {
        assert_eq!(add(2, 3), 5);
    }

    #[test]
    fn adults_are_eighteen_or_older() {
        assert!(is_adult(18));
        assert!(!is_adult(17));
    }
}
```

شغّلها بالأمر:

```bash
cargo test
```

يعني `#[cfg(test)]` أن كود الاختبار يُترجم للاختبارات فقط، فلا يثقل برنامجك. تعيش اختبارات التكامل (integration tests) في مجلد `tests/` وتستخدم حزمتك من الخارج، كما تفعل اختبارات مشروع Laravel في الجزء الثاني.

## جرّب بنفسك

1. اكتب `fn first_word<'a>(text: &'a str) -> &'a str` تُرجع الكلمة الأولى.
2. ابنِ قائمة مترابطة (linked list) بـ `Box` لثلاثة أرقام واطبع مجموعها.
3. أنشئ وحدة `shop` فيها هيكل `Cart` خاص، ودالتين عامتين `add_item` و`total`. واكتب اختبارات لكليهما.

## نقطة تحقق

1. لماذا تحتاج `longest` إلى تعليق للعمر؟ وماذا يعد به `'a` بخصوص المرجع المُرجَع؟
2. متى تختار `Rc` بدلاً من `Box`؟
3. ما الفرق بين `pub` والعنصر الخاص في الوحدة؟

---

# الفصل 10: التزامن (Concurrency) وغير المتزامن (Async)

## ستتعلم

- كيف تشغّل عملاً على عدة threads باستخدام `std::thread`.
- كيف تمرر القنوات (channels) الرسائل بأمان بين الـ threads.
- كيف يشارك `Arc` و`Mutex` البيانات القابلة للتعديل، وما الذي يضيفه `async`/`await` فوق ذلك.

## الـ Threads

**الـ thread** يشغّل كوداً إلى جانب كود آخر. تبدأه `thread::spawn`، وتنتظر `join` حتى ينتهي:

```rust
use std::thread;

fn main() {
    let handle = thread::spawn(|| {
        for i in 1..=3 {
            println!("worker {i}");
        }
    });

    println!("main keeps going");
    handle.join().unwrap();
}
```

قد يتغير ترتيب الخرج من تشغيل لآخر. هذه طبيعة الـ threads.

لاستخدام قيمة من `main` داخل الـ thread، انقلها إليه:

```rust
use std::thread;

fn main() {
    let name = String::from("Ada");
    let handle = thread::spawn(move || {
        println!("hello {name}");
    });
    handle.join().unwrap();
}
```

بدون `move`، سيستعير الإغلاق `name`، وسيرفض المترجم ذلك، لأن الـ thread قد يعيش أطول من `name`.

## القنوات (Channels): تمرير الرسائل

**القناة (channel)** لها مُرسِل ومستقبِل. شارك البيانات بإرسالها بدلاً من مشاركة الذاكرة:

```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();

    for id in 0..3 {
        let tx = tx.clone();
        thread::spawn(move || {
            tx.send(id * 10).unwrap();
        });
    }
    drop(tx);

    let mut results: Vec<i32> = rx.iter().collect();
    results.sort();
    println!("{results:?}");
}
```

تعني `mpsc` عدة منتجين ومستهلكاً واحداً. مهم جداً `drop(tx)`: لا ينهي المستقبِل حلقته إلا عندما يختفي كل المُرسِلين.

## الحالة المشتركة: `Arc` و`Mutex`

عندما يجب أن تعدّل الـ threads القيمة نفسها، اجمع نوعين:

- يسمح `Mutex<T>` لـ thread واحد في كل مرة بتغيير `T`. استدعِ `lock()` للوصول إليها؛ يُفكّ القفل تلقائياً عندما يخرج الحارس (guard) من نطاقه.
- `Arc<T>` هو `Rc` آمن بين الـ threads (عدّ مراجع ذري).

```rust
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let counter = Arc::new(Mutex::new(0));
    let mut handles = Vec::new();

    for _ in 0..5 {
        let counter = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            let mut n = counter.lock().unwrap();
            *n += 1;
        }));
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("result: {}", *counter.lock().unwrap());
}
```

الخرج دائماً `result: 5`. ينتظر كل thread دوره عند القفل.

استخدام `Rc` بدلاً من `Arc` مرفوض، لأن عداد `Rc` غير آمن عبر الـ threads:

```rust,fails
use std::rc::Rc;
use std::sync::Mutex;
use std::thread;

fn main() {
    let counter = Rc::new(Mutex::new(0));
    let c = Rc::clone(&counter);
    let handle = thread::spawn(move || {
        *c.lock().unwrap() += 1;
    });
    handle.join().unwrap();
}
```

يقول الخطأ إن `Rc<Mutex<i32>>` لا يمكن إرساله بأمان بين الـ threads. يوقف المترجم سباق البيانات قبل أن يحدث. هذا ما يقصده الناس بـ *التزامن الجريء (fearless concurrency)*.

## Async و Await

الـ threads ثقيلة: لكل منها مكدسه الخاص. من أجل آلاف اتصالات الشبكة، تستخدم Rust **async** بدلاً منها. تُرجع الدالة `async fn` *مستقبلاً (future)*، أي قيمة تكتمل لاحقاً. ينتظر `.await` دون أن يحجب الـ thread.

تعرّف المكتبة القياسية في Rust المستقبلات، لكنها لا توفر بيئة تشغيل (runtime) لتنفيذها. تستخدم المشاريع الحقيقية بيئة مثل **Tokio**، وتقوم عليها Laravel for Rust:

```rust,snippet
use std::time::Duration;

async fn fetch_price(item: &str) -> u32 {
    tokio::time::sleep(Duration::from_millis(100)).await;
    if item == "coffee" { 4 } else { 10 }
}

#[tokio::main]
async fn main() {
    let (a, b) = tokio::join!(fetch_price("coffee"), fetch_price("tea"));
    println!("{} {}", a, b);
}
```

ينتظر البحثان في الوقت نفسه، فيستغرق البرنامج كله حوالي 100 ms بدلاً من 200 ms. يشغّل السمة `#[tokio::main]` بيئة التشغيل. هذا المقطع جزئي لأنه يحتاج إلى حزمة `tokio`، التي تضيفها بالأمر `cargo add tokio --features full`.

قواعد يجب تذكرها:

- لا تحجب داخل الكود غير المتزامن. حلقة متزامنة طويلة أو `std::thread::sleep` توقف كل المهام على ذلك الـ thread. استخدم `tokio::time::sleep` بدلاً منها.
- الدوال غير المتزامنة لا تفعل شيئاً حتى تُنتظر (`await`) أو تُشغَّل (`spawn`).
- الأقفال التي تُمسك عبر `.await` قد تسبب deadlock. أبقِ الحارس قصيراً، أو استخدم `tokio::sync::Mutex`.

## اختيار الأداة المناسبة

| الموقف | الأداة |
| --- | --- |
| عدد قليل من المهام الثقيلة تعمل بالتوازي | الـ threads، `thread::spawn` |
| تمرير النتائج من العمال إلى مكان واحد | القنوات، `mpsc` |
| عداد أو ذاكرة تخزين مؤقت مشتركة | `Arc<Mutex<T>>` |
| طلبات شبكة كثيرة تنتظر | `async`/`await` مع بيئة تشغيل |

## جرّب بنفسك

1. شغّل أربعة threads يحسب كل منها مربع رقم. اجمع النتائج عبر قناة واطبعها مرتبة.
2. استخدم `Arc<Mutex<Vec<String>>>` بحيث يضيف ثلاثة threads أسماءها إلى القائمة. اطبع القائمة بعد `join`.
3. قارن الوقت الكلي لـ `tokio::join!` مع نسخة متسلسلة تستخدم `.await` مرتين.

## نقطة تحقق

1. لماذا يظهر `move` في إغلاقات `thread::spawn`؟
2. ما الفرق بين `Rc` و`Arc`؟
3. لماذا لا ينبغي أن تحجب أبداً داخل الكود غير المتزامن؟

---

**اكتمل الجزء الأول.** تعرف الآن لغة Rust نفسها. ينقل الجزء الثاني هذا إلى Laravel for Rust، بدءاً من تخطيط الإطار في الفصل 11.

---

# الفصل 11: جولة في Laravel for Rust

## ستتعلم

- ما هو Laravel for Rust، وكيف يرتبط بـ PHP Laravel وAxum وTokio.
- كيف يُنظَّم هذا المشروع، وأي مجلد مسؤول عن أي عمل.
- كيف يمر الطلب من الشبكة إلى الـ handler ثم يعود بالرد.

## ما هو Laravel for Rust

Laravel for Rust إطار عمل ويب متكامل (full-stack). وهو مبني على **Axum** (طبقة HTTP) و**Tokio** (بيئة التشغيل غير المتزامنة) اللذين تعرفتهما في الفصل 10. وفوقهما يضيف الميزات التي يعرفها مطورو PHP Laravel: التوجيه (routing)، والوسطاء (middleware)، والجلسات (sessions)، والتحقق من المدخلات (validation)، وORM، والترحيلات (migrations)، والطوابير (queues)، والبريد، وأدوات الاختبار، وأداة سطر أوامر.

إنه برنامج **تجريبي (beta)**. تقول وثائق الإطار إن الإصدارات قبل 1.0 قد تغيّر الواجهات البرمجية. يستخدم هذا الكتاب الإصدار 0.1.4 الذي يعتمد عليه هذا المشروع، ولا يعلّم إلا الواجهات الموثقة لهذا الإصدار.

قاعدة هذا الكتاب: **لا تخمّن واجهة برمجية أبداً**. عندما تشك، اقرأ أدلة Markdown التي يحملها الإطار داخل الحزمة في `~/.cargo/registry/src/.../laravel-rust-0.1.4/docs`. ودليل المساعد الذكي للمشروع يشير إلى المكان نفسه.

## مشروعك الأول

تحتاج إلى Rust 1.99 أو أحدث، وNode.js (لأدوات الواجهة الأمامية)، وGit. ثم:

```bash
laravel new my-app --rust
cd my-app
laravel dev
```

ينشئ `laravel new --rust` المشروع، وملف `.env` مع `APP_KEY` مولّد، ويثبّت الواجهة الأمامية. ويشغّل `laravel dev` الخادم، وعامل الطابور (queue worker)، وخادم Vite للواجهة الأمامية. افتح `http://127.0.0.1:8000`.

أمر CLI هو `laravel`. وهذان الأمران ستستخدمهما باستمرار:

| الأمر | الغرض |
| --- | --- |
| `laravel route:list` | يعرض كل مسار مع الـ handler والوسطاء (`-v`) |
| `laravel migrate` | يشغّل ترحيلات قاعدة البيانات التي لم تُنفَّذ بعد |

كل أمر آخر يظهر في `laravel list`.

## تنظيم المشروع

هذا المستودع هو القالب الأساسي **laravel-rust-base**. يتبع تنظيمه أعراف الإطار، ويضيف نمطاً للواجهة الخلفية مستوحى من مشروع AromaCare بلغة PHP Laravel. أهم المجلدات:

```text
src/
├── app.rs          configures the application: routes, middleware, errors, migrations
├── main.rs         starts the application
├── routes/         api.rs, web.rs, channels.rs: lists of URIs
├── http/
│   ├── handlers/   one module per resource: index, show, store, update, destroy
│   ├── requests/   validated input structs
│   ├── resources/  JSON shape of each model
│   ├── query_filter/ allow-listed filters, sorting and paging
│   ├── middleware/ admin gate, permission checks, locale
│   └── docs/       OpenAPI schemas
├── actions/        domain work: the functions handlers call
├── models/         database models, each with its factory and policy
├── events/ listeners/ jobs/ mail/   background and messaging code
├── config/         configuration structs
└── i18n/           languages
database/
├── migrations/     forward-only schema changes
lang/               en.json and ar.json translations
tests/              feature tests (HTTP level)
docs/               this project's own documentation
```

أنفع عادة على الإطلاق: **الـ handlers تبقى نحيفة، والـ actions هي التي تنجز العمل**. يقرأ الـ handler مدخلات مُنمطة، ثم يستدعي action واحدة، ويعيد رداً.

## مسار الطلب

عندما يستدعي العميل `POST /api/admin/examples` مع جسم JSON، يمر الطلب بهذه الخطوات (انظر `docs/02-request-flow.md` في المشروع):

1. **التوجيه (Routing).** يطابق `src/routes/api.rs` الـ URI. ويضيف Laravel البادئة `/api`.
2. **الوسطاء (Middleware).** تتحقق مجموعة الإدارة من مفتاح الإيقاف، ورمز الدخول (bearer token)، ومستخدم الإدارة، والصلاحية.
3. **الاستخراج (Extraction).** تُبنى معاملات الـ handler من الطلب. يتحقق `Valid<T>` من الجسم. إذا فشل التحقق لا يعمل الـ handler أبداً.
4. **الـ handler.** يستدعي action في `src/actions/`.
5. **الرد (Response).** يشكّل الـ resource البيانات، ويغلفها `api_base::created` بالغلاف JSON.
6. **الأخطاء (Errors).** أي خطأ على `/api/*` يصبح `{ "success": false, "error": ... }`.

هذا التسلسل هو قلب الإطار. كل فصل لاحق يضيف خطوة إليه.

## الإعدادات

يحتوي `.env` على القيم التي تختلف بين الأجهزة والخوادم: رابط قاعدة البيانات، وإعدادات الواجهة البرمجية، والأسرار. لا تُرفعه إلى Git أبداً. أما الإعدادات غير السرية فتعيش في `src/config/` وتُقرأ عبر مساعدات `config` في الإطار، بدلاً من نداءات `env` المتفرقة.

قاعدة البيانات الافتراضية في هذا المشروع هي SQLite:

```ini
DB_CONNECTION=sqlite
DATABASE_URL=sqlite://storage/app/database.sqlite?mode=rwc
```

تصف وثائق الإطار PostgreSQL وMySQL أيضاً. تبدّل بينهما بتغيير ميزة `database-*` للحزمة `laravel-rust` في `Cargo.toml`.

## جرّب بنفسك

1. شغّل `laravel new` وافتح المجلد الذي أنشأه.
2. شغّل `laravel route:list` وابحث عن المسار `/api/examples`.
3. افتح `src/app.rs` واذكر الأشياء الأربعة التي يسجّلها `configure()`.

## نقطة تحقق

1. ما المكتبتان في Rust اللتان يقوم عليهما Laravel for Rust؟
2. ما وظيفة الـ handler، وما وظيفة الـ action؟
3. أين تقرأ وثائق الإطار عندما تشك في واجهة برمجية؟

---

# الفصل 12: التوجيه والـ Handlers

## ستتعلم

- كيف تسجّل المسارات بـ `route.get` و`route.post` وما شابههما.
- كيف يستقبل الـ handler مدخلاته عبر **معاملات** مُنمطة (extractors).
- كيف يُنشئ `resource!` مسارات CRUD القياسية، وكيف تربط مساراً باسم الـ handler الخاص به.

## المسارات قائمة

ملف المسارات دالة تستقبل `Router`. في هذا المشروع يحتوي `src/routes/api.rs` على مسارات `/api`:

```rust,laravel
use laravel::prelude::*;

pub fn routes(route: &mut Router) {
    route.get("/version", version::show);
    route.get("/ping", ping::show);
}
```

كل سطر يربط **طريقة** (method) و**URI** و**handler**. طرق الـ router هي `get` و`post` و`put` و`patch` و`delete` و`options`. ومسار `GET` يجيب أيضاً على `HEAD`.

يُسمح بالإغلاقات للصفحات السريعة:

```rust,laravel
route.get("/greeting", async || "Hello World");
```

التطبيقات الحقيقية توجّه المسارات إلى **handlers** في وحداتها الخاصة، وهذا يبقي ملفات المسارات قصيرة.

## الـ Handlers

الـ handler دالة `async` في `src/http/handlers/`. معاملاتها تخبر Laravel بما تحتاجه:

```rust,laravel
use laravel::prelude::*;

pub async fn show(Params(id): Params<u64>) -> String {
    format!("User {id}")
}
```

يحلل `Params<u64>` الجزء `{id}` من الـ URI إلى `u64`. إذا لم يتحلل، يحصل الطلب على `404` ولا يعمل الـ handler أبداً.

أشهر المستخرجات:

| المعامل | ما يعطيك |
| --- | --- |
| نموذج (model) مثل `Example` | الصف الذي يسمّيه معامل المسار، أو `404` |
| `Authenticated<User>` | المستخدم المسجّل دخوله، أو إعادة توجيه للزوار |
| `Valid<T>` | جسم الطلب، بعد تحققه إلى `T` (الفصل 13) |
| `Query<T>` | سلسلة الاستعلام، محللة إلى بنية فلترة |
| `Params<T>` | معاملات المسار، مُنمطة |
| `Inject<T>` | خدمة من الحاوية (container) |
| `Request` و`Session` | الطلب الخام، أو الجلسة في مسارات `web` |

قاعدتان يجب تذكرهما:

1. `Valid<T>` و`Request` يقرآن الجسم، والجسم يُقرأ مرة واحدة فقط. ضع المعامل الذي يقرأ الجسم **أخيراً**.
2. إذا فشل الـ handler في الترجمة برسالة "this function can't handle requests"، أضف `#[debug_handler]` فوقه. عندها يشير المترجم إلى المعامل الصحيح.

## معاملات المسار والنماذج

المعامل الموضوع بين أقواس معقوفة يصبح معامل handler. وعندما يكون النوع نموذجاً، يجد Laravel الصف لك:

```rust,laravel
route.get("/examples/{example}", examples::show);
```

```rust,laravel
pub async fn show(example: Example) -> Json<ExampleResource> {
    // example was loaded from the database, or the request already got a 404
    todo!()
}
```

قيّد المعامل عندما تحتاج مفتاحاً معيناً. يوجّه هذا المشروع `GET /api/examples/slug/{example:slug}` بحيث يُعثر على المثال بواسطة الـ slug. ويغطي الفصل 14 مفاتيح المسارات.

## مسارات الموارد

تحتاج معظم الموارد إلى الإجراءات السبعة نفسها: `index` و`create` و`store` و`show` و`edit` و`update` و`destroy`. يسجّلها الماكرو `resource!` في سطر واحد:

```rust,laravel
use laravel::routing::resource;

use crate::http::handlers::api::examples;

resource!(examples::{index, show});
```

هذا يسجّل `index` و`show` فقط. أما ذكر الوحدة وحدها (`resource!(examples)`) فيسجّل كل الإجراءات التي تعرّفها. اسم الوحدة هو اسم المسار، فاجعله قصيراً وبصيغة الجمع (`examples`، `categories`).

اربط الوسطاء ببعض الإجراءات فقط:

```rust,laravel
resource!(categories)
    .middleware_for([Action::Index, Action::Show], can(Ability::Show))
    .middleware_for([Action::Store], can(Ability::Create));
```

## الربط بالـ handler

الروابط المكتوبة يدوياً تنكسر عندما يتغير المسار. بدلاً من ذلك، اربط بالـ **handler**:

```rust,laravel
let url = route!(examples::show, &example)?; // http://…/api/examples/42
let response = redirect!(examples::show, &example);
```

إذا أعدت تسمية الـ handler أو حذفته، يجد المترجم كل `route!` و`redirect!` يستخدمه. هذه شبكة أمان لا تحصل عليها مع الروابط النصية.

## المجموعات والبادئات والوسطاء

اجمع المسارات التي تشترك في بادئة أو وسيط. ومجموعة الإدارة في المشروع مثال حقيقي:

```rust,laravel
route
    .prefix("/admin")
    .middleware(ensure_admin_api_enabled)
    .group(admin::routes);
```

كل ما داخل `admin::routes` يقع تحت `/api/admin` ويمر بالوسيط أولاً. يشرح الفصل 15 حماية الإدارة بالتفصيل.

استخدم `route.get("/about", …)` لصفحة بلا منطق، و`route.view` أو `route.inertia` للصفحات التي تكفيها القوالب (انظر `routing.md` في وثائق الإطار).

## فحص المسارات

المسارات هي عقد التطبيق، فافحصها كثيراً:

```bash
laravel route:list
laravel route:list -v          # with middleware
laravel route:list --path=examples
```

تقارن اختبارات المشروع `route:list` مع مستند OpenAPI، فالمسار الموجود وغير الموثّق يُفشل البناء (الفصل 19).

## جرّب بنفسك

1. أضف مساراً `GET /api/hello/{name}` يُرجع `format!("Hello, {name}")`. استخدم `Params<String>`.
2. شغّل `laravel route:list` وابحث عن مسارك.
3. اجعل الـ handler يأخذ معاملاً ثانياً من نوع `Query<T>` وراقب ما يتغير في القائمة.

## نقطة تحقق

1. ماذا يفعل `Params<u64>` عندما يحتوي الـ URI على `abc`؟
2. لماذا يجب أن يكون `Valid<T>` آخر معامل؟
3. لماذا يكون `route!(examples::show, &example)` أأمن من كتابة `/api/examples/42` يدوياً؟

---

# الفصل 13: التحقق من المدخلات والطلبات

## ستتعلم

- كيف تصف مدخلات الطلب ببنية Rust باستخدام `#[laravel::input]`.
- كيف تضيف القواعد بـ `#[validate(...)]`، ولماذا تحتاج كل بنية مدخلات إلى قاعدة "من يحق له الإرسال".
- كيف تصل رسائل التحقق إلى المستخدم، وكيف تتصل بها الترجمات (`lang/en.json` و`lang/ar.json`).

## الفكرة

يستطيع العميل إرسال أي شيء. قد يكون السعر سالباً، والاسم فارغاً، والبريد الإلكتروني بلا معنى. يفحص التحقق المدخلات **قبل** أن يستخدمها كودك. في Laravel for Rust تصف المدخلات ببنية، ويشغّل الإطار القواعد قبل أن يبدأ الـ handler. فيستقبل الـ handler المدخلات التي اجتازت التحقق فقط.

قارن هذا بالفصل 5: القواعد تحوّل "حلّل وأمل" إلى "مُنمَط ومُدقَّق".

## بنية مدخلات

```rust,laravel
use laravel::prelude::*;

use crate::models::Post;

#[laravel::input(fills = Post)]
#[validate(anyone)]
pub struct StorePost {
    #[validate(required, max_length(255), unique(Post::title))]
    title: String,
    #[validate(required)]
    body: String,
}
```

ثلاثة أشياء تستحق الانتباه:

1. `#[laravel::input(fills = Post)]` يولّد تحليل (deserialisation) والتحقق، ويسمح للبنية بملء `Post` عند إنشائه.
2. `#[validate(anyone)]` يحدد من يحق له الإرسال. **كل** بنية تُتحقق من الطلب تحتاج إلى واحدة من: `anyone` أو `authenticated` أو دالة `authorize`. البنية بدونها لا تُترجم. وهذه قاعدة أمان مقصودة.
3. قواعد كل حقل تعمل بالترتيب الذي كُتبت به. ضع `required` أولاً عادةً.

حقل `String` يرفض أصلاً ما ليس نصاً. وحقل `u32` يرفض الأعداد السالبة والأعداد الكبيرة أكثر من حجمه. أنت تضيف قواعد فقط للمعنى *التجاري*.

## الـ Handler

يتحقق `Valid<T>` من الجسم، ويجب أن يكون آخر معامل:

```rust,laravel
use laravel::model::create;
use laravel::prelude::*;

pub async fn store(Valid(form): Valid<StorePost>) -> laravel::Result<Redirect> {
    let post = create!(Post { ..form }).await?;

    Ok(redirect!(show, post.id))
}
```

إذا كانت المدخلات غير صالحة:

- يُعاد توجيه طلب **النموذج (form)** إلى الصفحة السابقة مع الأخطاء والمدخلات القديمة؛
- ويحصل طلب **الواجهة البرمجية (API)** على رد `422` مع قائمة الأخطاء.

في واجهة هذا المشروع يبدو جسم `422` هكذا:

```json
{
  "success": false,
  "error": "<a short message, translated>",
  "errors": { "title": ["<the message for the title rule>"] }
}
```

يعتمد نص كل رسالة على لغة المستخدم (انظر أدناه). أما الشكل فهو ما يعد به غلاف المشروع (`docs/05-api-json.md`). تحقق من المخرج الفعلي بنفسك باختبار، ولا تثق بهذا المثال وحده.

## القواعد الشائعة

| القاعدة | المعنى |
| --- | --- |
| `required` | يجب أن يكون الحقل موجوداً وغير فارغ |
| `max_length(n)` | لا يتجاوز `n` حرفاً |
| `unique(Model::column)` | لا يوجد صف آخر بهذه القيمة |
| `unique(...)` مع `ignore = route("…")` | يتجاهل الصف الذي يجري تحديثه، فيحتفظ بقيمته |

تسرد `validation.md` في وثائق الإطار قواعد الأرقام والتواريخ والصيغ مثل البريد الإلكتروني والملفات وسجلات قاعدة البيانات وكلمات المرور والقواعد الشرطية. ابحث هناك قبل أن تكتب قاعدتك.

## التحديثات الجزئية بـ `Sometimes<T>`

قد يرسل `PUT` بعض الحقول فقط. ضع علامة `Sometimes<T>` على هذه الحقول حتى يحتفظ الحقل الغائب بقيمته القديمة. يستخدم هذا المشروع هذا النمط مع `UpdateExampleRequest` وطلبات التحديث المشابهة.

طلبات الإنشاء وطلبات التحديث عادةً بنيتان منفصلتان، لأن الأولى تحتاج حقولاً مطلوبة والثانية لا تحتاجها.

## سلاسل الاستعلام: `Query<T>`

تأتي الفلاتر من الرابط، مثل `?search=foo&sort=title&limit=20`. تستخدم `Query<T>` مع بنية `#[laravel::query]`. نمط الفلترة في المشروع أصرم من التحليل العادي:

- أعمدة الترتيب غير المعروفة تُحذف ولا تسبب خطأ؛
- قيمة `limit` تُقصر على المجال من 1 إلى 200؛
- كل فلتر مدرج في كتالوج يغذي أيضاً توثيق OpenAPI.

يبني الفصل 18 واحداً.

## الترجمات

تأتي رسائل التحقق من مفاتيح ترجمة مثل `validation.required` و`validation.max_length`. يجب أن توجد كل رسالة تستخدمها الواجهة البرمجية في `lang/en.json` و`lang/ar.json`، ويتحقق `cargo test` من ذلك.

تُختار اللغة بالترويسة `x-locale` (`en` أو `ar`)، ثم `Accept-Language`، ثم الإنجليزية. تُوضع أسماء الحقول تحت `attributes` في الملفين، مثل `"title": "العنوان"`. اقرأ `features/translations/README.md` في المشروع قبل إضافة حقل جديد.

## فحص المدخلات بنفسك

أحياناً تعتمد القاعدة على بيانات أخرى. أضف خطأً بعد التحقق باستخدام مساعدات الأخطاء في الإطار، أو تحقّق من قيمة خارج الطلب. يشرح `validation.md` الطريقتين؛ واجعل المنطق صغيراً وواضحاً.

## جرّب بنفسك

1. أنشئ `StoreComment { #[validate(required, max_length(500))] body: String }` مع `#[validate(anyone)]`.
2. اكتب handler يخزّنها ويعيد توجيهاً.
3. أرسل جسماً فارغاً بالأمر `curl -X POST … -H 'content-type: application/json' -d '{}'` واقرأ الرد `422`.
4. أضف رسالة عربية للحقل الجديد في `lang/ar.json` وأرسل `x-locale: ar`.

## نقطة تحقق

1. لماذا يجب أن تعلن كل بنية مدخلات `anyone` أو `authenticated` أو دالة `authorize`؟
2. ما الفرق بين طلب إنشاء وطلب تحديث يستخدم `Sometimes<T>`؟
3. لماذا لا يحتاج حقل `u32` إلى قاعدة تفحص الأعداد السالبة؟

---

# الفصل 14: النماذج والترحيلات والاستعلامات

## ستتعلم

- كيف تتحول بنية `#[model]` إلى جدول، وكيف تنشئ الترحيلات ذلك الجدول.
- كيف تقرأ الصفوف وتنشئها وتحدّثها وتحذفها باستعلامات مُنمطة.
- كيف تُنشئ المصانع (factories) بيانات الاختبار، وكيف تُعرَّف العلاقات.

## الترحيلات: المخطط تحت التحكم بالإصدارات

تعيش تغييرات المخطط في `database/migrations/` كملفات Rust. كل ملف فيه دالة `migrate` واحدة تُنفَّذ مرة واحدة لكل قاعدة بيانات. ملف الجدول النموذجي في المشروع، `database/migrations/2026_12_02_000000_create_examples_table.rs`، يُقرأ هكذا:

```rust,laravel
use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("examples", |table| {
            table.id();
            table.string("title").unique();
            table.string("slug").index();
            table.text("description").nullable();
            table.boolean("publish").default(false);
            table.timestamps();
        })
        .await
}
```

حقائق أساسية:

- يبدأ اسم الملف بطابع زمني UTC، فتعمل الترحيلات بالترتيب الذي أنشأتها به. أنشئ جديدة بـ `laravel make:migration create_categories_table`.
- الترحيلات **للأمام فقط (forward-only)**. لا يوجد `down`. للتراجع اكتب ترحيلاً جديداً. حذف عمود في الإنتاج قد يتلف البيانات.
- يكتب بانٍ المخطط SQL الصحيح لكل قاعدة بيانات.
- شغّلها بـ `laravel migrate`. يسجّل كل تشغيل ما نفّذه في جدول `migrations`.
- ضع كل تغيير جدول في ملف مستقل على MySQL، لأن MySQL يُثبّت عبارات DDL ضمنياً.

## النماذج

النموذج بنية موسومة بـ `#[model]`. كل حقل فيها عمود:

```rust,laravel
use laravel::model::{model, HasMany};
use laravel::time::Timestamp;

#[model]
pub struct Example {
    pub id: i64,
    pub title: String,
    pub slug: String,
    pub description: Option<String>,
    #[default]
    pub publish: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub translations: HasMany<ExampleTranslation>,
}
```

قواعد من `models.md` في وثائق الإطار:

- اسم الجدول هو اسم البنية بصيغة snake case ومجموعاً: `Example` تصبح `examples`، و`Category` تصبح `categories`. يمكن تغييره بـ `#[model(table = "...")]`.
- `Option<T>` تعني عموداً يقبل `NULL`.
- `#[default]` تعلّم عموداً له قيمة افتراضية في قاعدة البيانات، فيجوز أن تحذفه عند الإنشاء وتستلم القيمة المخزّنة لاحقاً.
- `#[has_many]` و`#[belongs_to]` تعلنان العلاقات. هذه الحقول ليست أعمدة.
- المفتاح الأساسي هو `id` افتراضياً. ومفتاح `i64` تعيّنه قاعدة البيانات.
- يشتق `#[model]` السمات `Clone` و`Debug` و`Serialize`، ويولّد `query` و`find` و`create` و`update` و`delete`. لا تسمِّ حقلاً بإحدى هذه الكلمات.

يستطيع ملف النموذج أن يحتوي أيضاً على مصنعه وسياسته، في الملف نفسه. يعرض `src/models/example.rs` في المشروع النمط الكامل.

## قراءة الصفوف

```rust,laravel
use laravel::prelude::*;

use crate::models::Post;

pub async fn index() -> laravel::Result<Json<Vec<Post>>> {
    let posts = Post::query()
        .filter(Post::votes.gt(100) & Post::published_at.is_not_null())
        .order_by(Post::published_at.desc())
        .get()
        .await?;

    Ok(Json(posts))
}
```

الأعمدة المُنمطة مثل `Post::votes` تحمل نوعها في Rust، فمقارنتها بنص تفشل وقت الترجمة بدلاً من وقت التشغيل. اجمع الشروط بـ `&` (و) و`|` (أو).

قراءات شائعة:

| النداء | يُرجع |
| --- | --- |
| `Post::find(id)` | `Option<Post>` |
| `.get()` | كل الصفوف المطابقة، كـ `Vec` |
| `.count()` | عدد الصفوف المطابقة |
| `.paginate(n)` | صفحة واحدة من الصفوف، ورقم الصفحة يُقرأ من `?page=` |

اقرن ترقيم الصفحات دائماً بـ `ORDER BY` حتمي ينتهي بـ `id` كفاصل، حتى لا تتكرر الصفوف أو تُتخطى بين الصفحات.

## كتابة الصفوف

أنشئ بـ `create!`، عادةً من بنية ملء مُتحقَّق منها (الفصل 13):

```rust,laravel
use laravel::model::create;

let post = create!(Post { ..input }).await?;
```

حدّث بـ `update!`. أما `PATCH` الذي يرسل بعض الحقول فقط، فاستخدم الحقول التي وصلت:

```rust,laravel
use laravel::model::update;

update!(user { ..input }).await?;
```

للحذف استخدم عملية `delete` الخاصة بالنموذج. يعرض `models.md` في الوثائق ("Deleting models") النداء الدقيق؛ تحقق منه هناك بدلاً من التخمين.

## منشئ الاستعلامات

تُبنى النماذج على منشئ الاستعلامات، وهو يعمل أيضاً على أي جدول بلا نموذج:

```rust,laravel
use laravel::db::{self, col};

let active: u64 = db::table("users")
    .filter(col("active").eq(true))
    .count()
    .await?;
```

لمعالجة آلاف الصفوف دون تحميلها كلها، استخدم `chunk_by_id`. يُرجع صفحات من الصفوف مرتبة بمفتاح عددي صحيح، فيستطيع الحلقة تحديث الصفوف أثناء قراءتها.

## المصانع: بيانات الاختبار

ينشئ المصنع صفوفاً واقعية للاختبارات والبذر (seeding). من `src/models/example.rs`:

```rust,laravel
#[factory(Example)]
pub struct ExampleFactory;

impl ExampleFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Example> {
        let title = fake.sentence();

        create!(Example {
            slug: title.slug(),
            title,
            description: fake.paragraph(),
            publish: true,
        })
    }

    pub fn draft(self) -> Self {
        self.state(|example, _| example.publish(false))
    }
}
```

ثم يستطيع الاختبار أن يقول `Example::factory().draft().create().await?`. يستخدم الفصل 17 المصانع في الاختبارات.

## العلاقات بإيجاز

`#[belongs_to]` على الابن و`#[has_many]` على الأب يربطان الصفوف. حمّلها عند الحاجة لا دائماً. يشرح `model-relationships.md` في الوثائق التحميل المتعجل (eager loading) و`with_count` وكيف تتجنب استعلامات N+1. استعلام N+1 هو استعلام واحد لكل عنصر في قائمة، وهو أكثر أخطاء الأداء شيوعاً.

## جرّب بنفسك

1. اكتب ترحيلاً ينشئ جدول `categories` فيه `name` (فريد) و`slug` وطوابع زمنية. ابدأ بـ `laravel make:migration create_categories_table`.
2. أنشئ نموذج `Category` المطابق بـ `#[model]`.
3. اكتب دالة تُرجع كل الفئات المنشورة مرتبة بالاسم.

## نقطة تحقق

1. لماذا الترحيلات للأمام فقط في Laravel for Rust؟
2. ماذا يغيّر `#[default]` في `create!`؟
3. لماذا يجب أن ينتهي كل `ORDER BY` في استعلام مرقّم الصفحات بـ `id`؟

---

# الفصل 15: الردود والمصادقة والصلاحيات

## ستتعلم

- أنواع الردود التي تُعيدها الـ handlers: `Json` و`Created` و`NoContent` وإعادات التوجيه وصفحات Inertia.
- كيف تصادق واجهة الإدارة برموز الدخول (bearer tokens)، وكيف تتحقق من مستخدمي الإدارة والصلاحيات.
- أي أجزاء هذه الحماية حقيقية، وأيها لم يُدقَّق بعد.

## الردود

يُعيد الـ handler أي شيء ينفّذ `IntoResponse`. وأشهرها:

```rust,laravel
use laravel::http::{Created, NoContent};
use laravel::prelude::*;

// 200 with JSON
pub async fn show(example: Example) -> Json<ExampleResource> { /* … */ todo!() }

// 201 with JSON
pub async fn store() -> Created<ExampleResource> { todo!() }

// 204, no body
pub async fn destroy() -> NoContent { NoContent }
```

| النوع المُرجَع | الحالة | يُستخدم بعد |
| --- | --- | --- |
| `Json<T>` | 200 | أي قيمة تنفّذ `Serialize` |
| `Created` | 201 | إنشاء مورد |
| `NoContent` | 204 | الحذف |
| `redirect!(…)` | 302 | إرسال نموذج |
| `inertia::render(…)` | 200 | صفحة React أو Vue أو Svelte مع خصائصها |
| `Html::raw(…)` | 200 | HTML تثق به |

الحقول المُعلَّمة بـ `#[serde(skip)]` لا تصل إلى JSON أبداً. يستخدم نموذج `User` ذلك لكلمة المرور.

في هذا المشروع لا تعيد ردود الواجهة البرمجية `Json<T>` مجرداً. بل تمر عبر `api_base::ok` أو `created` أو `paginated`، فتغلف البيانات بغلاف `{ success, message, data }`. هذه قاعدة للمشروع لا للإطار، وهي تُبقي محلل كل عميل بسيطاً.

## من يستدعي؟

هناك نوعان من المسارات:

- مسارات `web` تستخدم **جلسة (session)** وملفات تعريف الارتباط (cookies). تستخدمها النماذج وصفحات Inertia. و`Authenticated<User>` يعيد توجيه الزوار إلى صفحة الدخول.
- مسارات `api` **عديمة الحالة (stateless)**. يرسل العميل رمزاً في ترويسة.

واجهة الإدارة في هذا المشروع مسار `api`. وتصميم مصادقتها موثّق في `features/auth/README.md`:

1. يسجّل المستخدم الدخول بـ `POST /api/admin/auth/login` (البريد الإلكتروني وكلمة المرور). تُتحقق كلمة المرور من تجزئتها (hash).
2. يُنشئ الخادم **رمز وصول (access token)** عشوائياً، ويخزّن فقط **تجزئته** SHA-256 في جدول `personal_access_tokens`، ويعيد الرمز مرة واحدة.
3. كل طلب لاحق يرسل `Authorization: Bearer <token>`. يجزّئ **حارس الطلب (request guard)** قيمة الترويسة ويبحث عنها.
4. يُدوَّر **رمز التجديد (refresh token)** في كل استخدام. إعادة استخدام رمز تجديد قديم تُلغي العائلة كلها.

تخزين التجزئة فقط يعني أن قاعدة البيانات المسرّبة لا تسرّب رموزاً حية. هذا النمط الذي توصي به `authentication.md` في الإطار.

## حماية المسارات

من `src/routes/api.rs`، تُطبَّق الطبقات على مجموعة الإدارة:

```rust,laravel
resource!(examples)
    .middleware_for([Action::Index, Action::Show], can(Ability::Show))
    .middleware_for([Action::Store], can(Ability::Create))
    .middleware_for([Action::Update], can(Ability::Update))
    .middleware_for([Action::Destroy], can(Ability::Delete));
```

ثم يمر كل طلب بالفحوص التالية بالترتيب:

1. `ensure_admin_api_enabled`: مفتاح إيقاف يغلق واجهة الإدارة كلها عندما تكون `ADMIN_API_ENABLED` قيمتها false.
2. `Authenticate::via::<AdminTokens>()`: رمز bearer صالح، وإلا فالرد `401`.
3. `ensure_admin_user`: يجب أن يكون المستخدم مديراً نشطاً، وإلا فالرد `403`.
4. `ensure_permission(...)`: يجب أن يملك المستخدم الصلاحية لهذا الإجراء، وإلا فالرد `403`.

تأتي الصلاحيات من تعداد `PermissionSection` (مثل `Example`) و`Ability` (`Show` و`Create` و`Update` و`Delete`). يمنح الدور `MANAGE_EXAMPLE` كل القدرات للقسم، أو صلاحية محددة مثل `PERMISSION_CREATE_EXAMPLE`. ودور `SUPER_ADMIN` يمنح كل شيء.

## إنشاء أول مدير

لا يخزّن المشروع كلمة مرور أبداً. أنشئ أول مدير من سطر الأوامر:

```bash
laravel migrate
laravel admin:create --email you@example.com --name "Your Name"
```

ينشئ الأمر المستخدم ويمنحه الدور `SUPER_ADMIN`. اتبع مطالبات الأمر لكلمة المرور، فهو لا يخزّنها في المستودع أبداً. ينفّذ أمر `laravel install` في المشروع الخطوات نفسها بشكل موجّه.

ثم سجّل الدخول:

```bash
curl -s -X POST http://127.0.0.1:8000/api/admin/auth/login \
  -H 'content-type: application/json' \
  -d '{"email":"you@example.com","password":"<your password>"}'
```

اضبط `ADMIN_API_ENABLED=true` في `.env` أولاً. وقيمته الافتراضية `false`.

## الاختبار بصفة مستخدم

تتجاوز الاختبارات الحارس بأن تتصرف كمستخدم مباشرة:

```rust,laravel
app.get("/api/admin/examples")
    .acting_as(&app::testing::super_admin().await?)
    .await
    .assert_ok();
```

هذا هو الشكل الذي يفرضه `AGENTS.md` في المشروع.

يغطي الفصل 17 هذا. واكتب دائماً اختبار `403` واحداً لكل صلاحية، حتى يُفشل أي فحص مفقود اختباراً.

## ما الذي لم يكتمل

يقول `features/auth/README.md` في المشروع صراحة إن هذه المصادقة **حقيقية لكنها غير مدققة**. قبل الإطلاق العام تحتاج إلى:

- مراجعة أمنية لتدفقات الدخول وإعادة التعيين والرموز؛
- حدود معدل مضبوطة على حركة مرورك (يدرجها README تحت "Limits")؛
- إدارة الأسرار لـ `APP_KEY` وبيانات اعتماد البريد؛
- خطة لأجهزة 2FA المفقودة ورموز الاسترداد.

وصف تطبيقك بأنه "آمن" لمجرد استخدامه للرموز والتجزئات مبالغة. الأمان عملية مستمرة.

## جرّب بنفسك

1. اقرأ `src/http/middleware/admin_api.rs`. وابحث عن المكان الذي يُعاد فيه `403` عند غياب صلاحية.
2. أنشئ مديراً بـ `laravel admin:create`، وسجّل الدخول بـ `curl`، واستدعِ `GET /api/admin/examples` بالرمز.
3. استدعِ العنوان نفسه دون الترويسة، ودوّن رمز الحالة.

## نقطة تحقق

1. لماذا يخزّن الخادم تجزئة رمز الوصول بدلاً من الرمز نفسه؟
2. ما الفرق بين `401` و`403` في واجهة الإدارة؟
3. لماذا لا يغني مفتاح الإيقاف عن فحوص الرمز والصلاحية؟

---

# الفصل 16: الطوابير والمهام والأحداث

## ستتعلم

- لماذا ينبغي تنفيذ بعض الأعمال بعد إرسال الرد، داخل **طابور (queue)**.
- كيف تكتب مهمة (job) بـ `#[derive(Queueable)]` و`#[job]` وترسلها.
- كيف تشغّل العامل (worker)، وكيف تختبر أن المهمة وُضعت في الطابور.

## لماذا الطوابير

لا ينبغي أن ينتظر المستخدم بينما يرسل خادمك خمسين بريداً أو يعالج فيديو مرفوعاً. يخزّن **الطابور** هذا العمل كـ *مهمة*. ينتهي الطلب فوراً، ويشغّل **عامل (worker)** منفصل المهمة في الخلفية.

استخدم الطابور للأعمال البطيئة، والأعمال التي تتحدث مع خدمات أخرى، والأعمال التي يمكن إعادة محاولتها. واستخدم `task::background` في الإطار للأعمال الصغيرة التي لا يضر فقدانها إذا أُعيد تشغيل العملية.

## كتابة مهمة

من `queues.md` في الإطار، المهمة بنية مع `impl`:

```rust,laravel
// src/jobs/process_podcast.rs
use laravel::queue::{Queueable, job};

use crate::models::Podcast;

#[derive(Queueable)]
pub struct ProcessPodcast {
    pub podcast_id: i64,
}

#[job]
impl ProcessPodcast {
    async fn handle(self) -> laravel::Result<()> {
        let podcast = Podcast::find_or_fail(self.podcast_id).await?;

        // process the podcast…

        Ok(())
    }
}
```

ثلاث قواعد:

1. تُ**سلسَل (serialised)** المهام قبل أن تنتظر في الطابور. خزّن بيانات بسيطة (معرّفات ونصوصاً وأرقاماً)، لا اتصالات مفتوحة ولا مقابض ملفات.
2. يستهلك `handle` القيمة `self`. ويجوز له أن يأخذ خدمات بـ `Inject<T>` وإعدادات بـ `Section<T>`.
3. تستطيع المهمة أن تخزّن **نموذجاً** مباشرة. يخزّن Laravel المفتاح فقط ويعيد تحميل نسخة جديدة عند تشغيل المهمة. وإذا حُذف الصف في الأثناء، تُسقط المهمة دون تشغيل.

تُكتشف المهام تلقائياً: ضعها في `src/jobs/` ولا شيء تسجّله.

## الإرسال

أرسل بـ `dispatch()` على قيمة المهمة:

```rust,laravel
ProcessPodcast { podcast_id: podcast.id }.dispatch().await?;
```

تُسلسل الخيارات قبل الإرسال: اسم الطابور، والتأخير، والاتصال. يسردها `queues.md` في الإطار تحت "Connections, queues, and delays". وكن حذراً عند الإرسال داخل معاملة قاعدة بيانات: قد تعمل المهمة قبل أن تُثبَّت المعاملة. يشرح قسم "Database transactions" في الدليل هذا السلوك.

## الإعدادات

افتراضياً يخزّن المشغّل `database` المهام في جدول `jobs`. ويُحدَّد الاتصال الافتراضي بـ `QUEUE_CONNECTION`. ويُدعم Redis وAmazon SQS عبر متغيراتهما الخاصة.

يأتي ترحيل الجدول من ماكرو في الإطار، داخل ملف ترحيل:

```rust,laravel
laravel::queue::tables!();
```

## تشغيل العامل

```bash
laravel queue:work
laravel queue:work --queue=high,default
```

يشغّل `laravel dev` عاملاً بجانب الخادم أثناء التطوير. وفي الإنتاج تشغّل العمال كعمليات مستقلة، وتعيد تشغيلها بعد كل نشر حتى تحمّل الشيفرة الجديدة. يغطي قسم "Running workers in production" في الدليل مديري العمليات.

## المهام الفاشلة

المهمة التي تستمر في الفشل تُنقل إلى جدول `failed_jobs`، حيث تستطيع فحصها وإعادة محاولتها. حدّد عدد المحاولات وأوقات المهلة لكل مهمة، حتى لا تعطّل مهمة سيئة الطابور كله.

## الأحداث والمستمعون

**الحدث (event)** يعلن أن شيئاً وقع، مثل "نُشر منشور". و**المستمعون (listeners)** يتفاعلون معه. أبقِ الأحداث صغيرة وسمِّها بصيغة الماضي (`PostPublished`). اجمع الأحداث والمستمعين المرتبطين في `src/events/` و`src/listeners/`؛ ويمكن أن يُوضع المستمع نفسه في طابور حتى لا ينتظر الطلب.

## اختبار المهام

اختبر أن المهمة الصحيحة أُرسلت، دون أن تُشغَّل. يعترض `queue::fake()` المهام:

```rust,laravel
use laravel::queue;
use laravel::testing::prelude::*;

#[laravel::test]
async fn uploading_a_podcast_queues_processing(app: Application) {
    let queue = queue::fake();

    app.post("/podcasts").json(json!({ "title": "Episode 1" })).await.assert_redirect();

    queue.assert_pushed::<ProcessPodcast>();
    queue.assert_pushed_times::<ProcessPodcast>(1);
}
```

اختبر منطق المهمة نفسها على حدة: أنشئ صفاً بمصنع، ثم ابنِ المهمة، واستدعِ `handle`، وتحقق من النتيجة. يعرض قسم "Testing a job" في `queues.md` هذا النمط.

## جرّب بنفسك

1. اكتب مهمة `SendWelcomeEmail { user_id: i64 }` يحمّل `handle` فيها المستخدم بـ `User::find_or_fail` ويعيد `Ok(())`.
2. أرسلها من handler بعد نجاح التسجيل.
3. اكتب اختباراً يستدعي نقطة التسجيل ويتحقق من `assert_pushed::<SendWelcomeEmail>()`.

## نقطة تحقق

1. لماذا ينبغي أن تخزّن المهمة معرّفاً بدلاً من اتصال قاعدة بيانات حي؟
2. ماذا يحدث لنموذج في الطابور حُذف صفه قبل أن يشغّله العامل؟
3. ما الفرق بين المهمة والحدث؟

---

# الفصل 17: اختبار تطبيقات Laravel for Rust

## ستتعلم

- كيف ترسل اختبار الميزة (feature test) طلبات HTTP حقيقية عبر تطبيقك كله.
- كيف تتحقق من رموز الحالة ومحتوى JSON وقاعدة البيانات.
- كيف تزيّف (fake) الطوابير والبريد، وتتصرف كمستخدم، وتتحكم في الزمن.

## لماذا اختبارات الميزات

تفحص اختبارات الوحدة دالة واحدة. أما **اختبارات الميزات (feature tests)** فتفحص طلباً كاملاً: التوجيه، والوسطاء، والتحقق، والـ handler، والـ action، والرد. يتيح Laravel for Rust إرسال الطلبات إلى تطبيقك داخل العملية نفسها دون فتح منفذ شبكة، فتكون الاختبارات سريعة وواقعية.

```rust,laravel
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_application_returns_a_successful_response(app: Application) {
    app.get("/").await.assert_ok();
}
```

ينفّذ `app.get("/")` خط الوسطاء والتوجيه والأخطاء كاملاً. ويتحقق `assert_ok()` من الرمز `200`.

## تنظيم الاختبارات

- اختبارات الوحدة في الملف نفسه مع الشيفرة، داخل `#[cfg(test)]` (الفصل 9).
- اختبارات الميزات في `tests/`، ملف لكل مورد: `tests/examples.rs` و`tests/admin_auth.rs`.

تعيش أدوات الاختبار في المشروع داخل `src/testing.rs`. وتبني اختباراتك التطبيق بهذه الأدوات، فتحصل على إعدادات الاختبار:

```rust,laravel
fn admin_app() -> Application {
    app::testing::configure().with_env("ADMIN_API_ENABLED", "true").create()
}
```

يغيّر `with_env` متغيراً واحداً لتطبيق اختبار واحد. ولكل اختبار تطبيقه الخاص، وقاعدة بياناته الخاصة إذا فُعّل تجديد قاعدة البيانات.

شغّل الاختبارات:

```bash
cargo test                  # everything
cargo test examples         # only tests whose names contain "examples"
```

## إرسال الطلبات

تبدو طلبات الاختبار كطلبات التطبيق:

```rust,laravel
app.get("/api/examples").await;
app.get(format!("/api/examples/{}", id)).await;
app.post("/podcasts").json(json!({ "title": "Episode 1" })).await;
```

ضع الترويسات وأرسل المدخلات في السلسلة نفسها، واستخدم `.acting_as(&user)` لتتخطى خطوة الدخول لمستخدم:

```rust,laravel
app.get("/api/admin/examples")
    .acting_as(&app::testing::super_admin().await?)
    .await
    .assert_ok();
```

## التأكيدات

اربط التأكيدات على الرد:

```rust,laravel
app.get("/api/examples")
    .await
    .assert_ok()
    .assert_json(json!({
        "success": true,
        "statusCode": 200,
        "pagination": { "page": 1, "limit": 10, "pages": 1, "totalItems": 1 },
    }))
    .assert_json_path("pagination.items.0.title", "Visible")
    .assert_json_missing_path("pagination.items.0.publish");
```

تأكيدات مفيدة:

| التأكيد | يتحقق من |
| --- | --- |
| `assert_ok()`، `assert_not_found()` | رمز الحالة |
| `assert_redirect()` | حدوث إعادة توجيه |
| `assert_json(...)` | تطابق جزء من JSON |
| `assert_json_path(path, value)` | قيمة واحدة عند مسار، مثل `data.id` |
| `assert_json_missing_path(path)` | غياب حقل، وهذا يثبت أنه مخفي |

تأكيد `assert_json_missing_path` مهم. يجب ألا تسرّب واجهة منشورة حقولاً مثل `publish` أو المعرّفات الداخلية، ولا يوجد ما يضمن ذلك غير الاختبار.

## المصانع وقاعدة البيانات

أنشئ البيانات بالمصانع (الفصل 14):

```rust,laravel
let draft = Example::factory().draft().create().await?;
let published = create!(Example::factory() { title: "Hello World", slug: "hello-world" }).await?;
```

ثم تحقق منها:

```rust,laravel
app.get(format!("/api/examples/{}", draft.id)).await.assert_not_found();

app.get("/api/examples/slug/hello-world")
    .await
    .assert_ok()
    .assert_json_path("data.title", "Hello World");
```

يُظهر الاختبار السابق القاعدة أيضاً: **يجب ألا يظهر المسودة على الموقع العام.** اختبر القاعدة، لا المسار السعيد فقط.

## تزييف الخدمات

استبدل الآثار الجانبية بنسخ مزيفة، حتى لا ترسل الاختبارات بريداً حقيقياً أو تضع مهام حقيقية في الطابور:

```rust,laravel
use laravel::queue;
use laravel::mail;

let queue = queue::fake();
let mail = mail::fake();
```

بعد الطلب تحقق مما حدث: `queue.assert_pushed::<Job>()`، أو افحص البريد الذي سجّله الزيف. أظهر الفصل 16 زيف الطابور.

## الزمن

لا تستدعِ ساعة النظام مباشرة أبداً. استخدم `laravel::now()` حتى تستطيع الاختبارات تحريك الزمن. يعرض قسم "Time travel" في `testing.md` الإطار `app.travel(...)`. اختبر انتهاء الصلاحية (رمز صالح لساعة) بتحريك الزمن، لا بالنوم.

## اختبار الأخطاء والتحقق

يتحقق اختبار `422` من أن المدخلات غير الصالحة مرفوضة وأن الرسالة صحيحة. أرسل مدخلات سيئة، ثم تحقق من الرمز ومفاتيح الأخطاء:

```rust,laravel
app.post("/api/admin/examples")
    .acting_as(&app::testing::super_admin().await?)
    .json(json!({}))
    .await
    .assert_unprocessable();
```

يسرد `testing.md` في الإطار `assert_status(code)` لأي رمز، ومساعدات مسماة مثل `assert_unprocessable()` للحالات الشائعة.

اختبر دائماً مسار الفشل لكل نقطة تضيفها. معظم الأخطاء تعيش هناك.

## بوابة الجودة

يشغّل `scripts/check.sh` في المشروع ما يشغّله CI:

```bash
scripts/check.sh
```

يفحص التنسيق (`cargo fmt`)، ويفحص الشيفرة بتحويل التحذيرات إلى أخطاء (`cargo clippy -- -D warnings`)، ويشغّل اختبارات حزمة OpenAPI، ويشغّل اختبارات التطبيق، ويتأكد أن `docs/openapi.json` محدّث. لا يُعدّ التغيير منتهياً قبل أن ينجح.

## جرّب بنفسك

1. اكتب اختبار ميزة لـ `GET /api/examples` ينشئ مثالين منشورين ومسودة واحدة، ثم يتحقق من أن `totalItems` يساوي 2.
2. اكتب اختباراً يُعيد فيه `POST` بجسم فارغ الرمز `422`.
3. شغّل `scripts/check.sh` واقرأ مخرج كل خطوة.

## نقطة تحقق

1. ماذا يغطي اختبار الميزة مما لا يغطيه اختبار الوحدة؟
2. لماذا تتحقق من غياب حقل، لا من وجود الحقول المتوقعة فقط؟
3. لماذا تستخدم `laravel::now()` بدلاً من ساعة النظام في الشيفرة التي ستختبرها الاختبارات؟

---

# الفصل 18: بناء مورد من البداية إلى النهاية

يبني هذا الفصل ميزة حقيقية: **الفئات (categories)**، تُقدَّم للعموم عند `/api/categories` ويديرها المديرون عند `/api/admin/categories`. قائمة المراجعة الرسمية هي `docs/03-adding-a-resource.md` في المشروع. اتبعها خطوة بخطوة. كل خطوة أدناه تذكر الملف الذي تنسخه.

مورد `examples` يفعل كل شيء بالفعل. مهمتك أن تنسخه، وتعيد تسميته، وتفهم كل جزء منه.

## الخطوة 0: خطّط للمورد

اكتب الحقول قبل أن تكتب أي شيء:

| الحقل | النوع | القواعد |
| --- | --- | --- |
| `id` | عدد صحيح | تعيّنه قاعدة البيانات |
| `name` | نص | مطلوب، 255 حرفاً على الأكثر، فريد |
| `slug` | نص | يُولَّد من الاسم |
| `publish` | قيمة منطقية | الافتراضي `false` |
| `created_at`، `updated_at` | طوابع زمنية | تلقائية |

التخطيط يوفر ساعات. معظم الأخطاء في مشاريع Laravel for Rust حقل موجود في طبقة وغائب عن أخرى.

## الخطوة 1: الترحيل

```bash
laravel make:migration create_categories_table
```

عدّل الملف المُنشأ، وانسخ الأعمدة من ترحيل المثال:

```rust,laravel
use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("categories", |table| {
            table.id();
            table.string("name").unique();
            table.string("slug").index();
            table.boolean("publish").default(false);
            table.timestamps();
        })
        .await
}
```

ثم شغّل `laravel migrate`.

## الخطوة 2: النموذج والمصنع

انسخ `src/models/example.rs` إلى `src/models/category.rs`. غيّر `Example` إلى `Category`، واضبط الحقول لتطابق الجدول، واحتفظ بالمصنع. ثم صدّره من `src/models/mod.rs`:

```rust,laravel
mod category;
pub use category::{Category, CategoryFactory};
```

احتفظ بالنموذج ونطاقاته وسياسته ومصنعه في ملف واحد. يعرض الفصل 14 هذا النمط.

## الخطوة 3: الفلتر

تحوّل بنية الفلتر `?search=…&sort=…&limit=…` إلى استعلام قاعدة بيانات. انسخ `src/http/query_filter/example_filter.rs` إلى `category_filter.rs` وغيّر:

- الحقول القابلة للفلترة (مثل `search`)؛
- أعمدة الترتيب المسموح بها (`id` و`name` و`created_at`)، لأن أي عمود آخر يُحذف؛
- الدالة `apply`، التي تضيف الشروط وتنتهي دائماً بـ `id` كفاصل؛
- ثابت `CATALOG` يسرد كل فلتر. يغذي الكتالوج مستند OpenAPI ونقطة `options`، فاجعله دقيقاً.

أضف الكتالوج إلى `catalogs()` في `src/http/query_filter/catalog.rs`. يفشل اختبار المشروع `documented_sort_columns_match_the_filter` إذا اختلفا.

## الخطوة 4: الطلبات

انسخ `src/http/requests/admin/example_request.rs` إلى `category_request.rs`:

- `StoreCategoryRequest`: الحقول المطلوبة بأنواع عادية، والاختيارية كـ `Option<T>`.
- `UpdateCategoryRequest`: كل حقل `Sometimes<T>`، فيحتفظ الحقل الغائب بقيمته.
- `unique` عند التحديث يستخدم `ignore = route("category")`، حتى لا تكون الفئة "مأخوذة" من قِبل نفسها.
- لكل قاعدة مفتاح ترجمة رسالةً لها.

أضف أسماء الحقول تحت `attributes` في **الملفين**: `lang/en.json` و`lang/ar.json`. وصدّر الأنواع من `src/http/requests/admin/mod.rs`.

## الخطوة 5: الموارد (Resources)

يقرر المورد أي الحقول تصل إلى العميل. انسخ مورديْ المثال:

- `src/http/resources/example_resource.rs` إلى `category_resource.rs` الخاص بالإدارة؛
- `src/http/resources/website/example_resource.rs` إلى نسخة الموقع.

الحقول التي تظهر في عرض التفاصيل فقط قيمها `Option`، وتُملأ عندما تكون المجموعة `Details`. ونسخة الموقع تعرض الفئات المنشورة فقط، باللغة التي يطلبها الطلب.

## الخطوة 6: الـ Actions

انسخ `src/actions/examples.rs` إلى `src/actions/categories.rs`، واحتفظ بالدوال التي تحتاجها فقط، وصرّح بـ `pub mod categories;` في `src/actions/mod.rs`.

الـ action دالة async عادية. فيها يحدث العمل، ولذلك يمكن اختبارها دون HTTP:

```rust,laravel
pub async fn create(input: StoreCategoryRequest) -> laravel::Result<Category> {
    create!(Category { ..input }).await
}
```

## الخطوة 7: الـ Handlers

الـ handlers نحيفة. انسخ `src/http/handlers/api/examples.rs` إلى `api/categories.rs` للموقع، و`api/admin/examples.rs` إلى `api/admin/categories.rs` للمديرين. صرّح بالوحدتين في ملفي `mod.rs` الخاصين بهما.

يقرأ الـ handler المدخلات، ويستدعي action واحدة، ويعيد الغلاف:

```rust,laravel
pub async fn store(Valid(input): Valid<StoreCategoryRequest>) -> laravel::Result<Created<CategoryResource>> {
    let category = actions::categories::create(input).await?;

    Ok(api_base::created(CategoryResource::make(&category, SerializedGroup::Details)))
}
```

تحقق من الشكل: تعيد `api_base::created` الرمز `201` مع `{ success, message, data }`. وقاعدة المشروع أن كل رد من الواجهة البرمجية يمر عبر مورد وغلاف.

## الخطوة 8: الصلاحيات

أضف متغيراً إلى `PermissionSection` في `src/constant/permission_type.rs`، وإلى `PermissionSection::ALL`:

```rust,laravel
pub enum PermissionSection {
    Example,
    Category,
}
```

الآن يحتاج المدير إلى `MANAGE_CATEGORY`، أو `PERMISSION_SHOW_CATEGORY` للقراءة، وهكذا. ويملك `SUPER_ADMIN` كل شيء تلقائياً.

## الخطوة 9: المسارات

في `src/routes/api.rs`، أضف المسارات العامة داخل `website`، ومسارات الإدارة داخل `admin::routes` مع صلاحية لكل إجراء:

```rust,laravel
// website
{
    use crate::http::handlers::api::categories;
    resource!(categories::{index, show});
}

// admin, inside the signed-in group
{
    use crate::http::handlers::api::admin::categories;
    resource!(categories)
        .middleware_for([Action::Index, Action::Show], can(Ability::Show))
        .middleware_for([Action::Store], can(Ability::Create))
        .middleware_for([Action::Update], can(Ability::Update))
        .middleware_for([Action::Destroy], can(Ability::Delete));
}
```

استورد الوحدة باسم `categories` داخل كتلة صغيرة. ولا تكتب أبداً `resource!(admin::categories)`، لأن الإطار سيعامل `admin` كمورد أب.

شغّل `laravel route:list` وتأكد أن كل مسار يظهر مع وسطائه.

## الخطوة 10: التوثيق

مستند OpenAPI **يُولَّد** من الشيفرة. لا تعدّل `docs/openapi.json` يدوياً أبداً. الخطوات:

1. انسخ `src/http/docs/schemas/example.rs` إلى `category.rs` وصف حقول JSON وحقول الطلب.
2. انسخ `src/http/handlers/api/openapi/examples.rs` إلى `categories.rs` وصرّح بالمورد وعملياته، مستخدماً الكتالوج لمعاملات الاستعلام.
3. سجّل الوحدة في `src/http/handlers/api/openapi/mod.rs`، داخل `modules()`. بدون هذا السطر لا تظهر العمليات.
4. شغّل `laravel openapi:generate`.

لا يملك الإطار تعليقات توضيحية لكل مسار. فتصريح واحد ينتج كل عملية بمعاملاتها ورموز أخطائها.

## الخطوة 11: الاختبارات

انسخ `tests/examples.rs` إلى `tests/categories.rs` واكتب على الأقل:

- اختبار قائمة عامة (المنشور فقط)؛
- اختبار مسودة (`404` على الموقع)؛
- اختبار إنشاء مع `201`؛
- اختبار `422` لمدخلات غير صالحة؛
- اختبار `403` لكل صلاحية، لمستخدم لا يملكها.

```rust,laravel
#[laravel::test]
async fn a_user_without_permission_cannot_create_a_category(app: Application) -> laravel::Result<()> {
    app.post("/api/admin/categories")
        .acting_as(&app::testing::admin_with(&[]).await?)
        .json(json!({ "name": "Books" }))
        .await
        .assert_forbidden();

    Ok(())
}
```

تأخذ `admin_with` قائمة بأسماء الصلاحيات، مثل `"PERMISSION_SHOW_CATEGORY"`، وتنشئ مديراً نشطاً يملك تلك الصلاحيات فقط. والقائمة الفارغة تعطي مديراً بلا صلاحيات. ويستخدمها `tests/admin_auth.rs` في المستودع بهذه الطريقة.

## الخطوة 12: البوابة

```bash
scripts/check.sh
```

يجب أن ينجح كل شيء. إذا كان `check.sh` أخضر، فالمورد متسق عبر المسارات والتحقق والصلاحيات والتوثيق والاختبارات.

## قائمة المراجعة

استخدم قائمة المراجعة من `docs/03-adding-a-resource.md` في المشروع. علّم كل سطر:

- الترحيل، و`laravel migrate`
- النموذج والمصنع، مع التصدير
- الفلتر و`CATALOG`، مع إضافته إلى `catalogs()`
- طلبات الإنشاء والتحديث، مصدّرة، مع الترجمات
- موارد الإدارة والموقع، مصدّرة
- وحدة الـ actions، مصرّح بها
- الـ handlers للموقع والإدارة، مصرّح بها
- متغير `PermissionSection`
- مسارات الإدارة مع صلاحية لكل إجراء
- مخططات التوثيق، والوحدة، والإدخال في `modules()`، و`laravel openapi:generate`
- ملفات اللغة: `attributes` في `en` و`ar` معاً
- اختبارات الميزات، بما فيها حالات `403`
- `scripts/check.sh` أخضر

## جرّب بنفسك

نفّذ القائمة كاملة لمورد `Tag` بحقل واحد هو `name`. هو صغير عن قصد: الغاية أن ترى كل طبقة مرة واحدة.

## نقطة تحقق

1. بأي ترتيب تعمل الطبقات لطلب `POST /api/admin/categories`؟
2. لماذا تأخذ الـ action المدخلات المتحقَّق منها بدلاً من الطلب الخام؟
3. لماذا يجب أن يُولَّد مستند OpenAPI، لا أن يُعدَّل يدوياً؟

---

# الفصل 19: من المشروع إلى الإنتاج

## ستتعلم

- كيف تتحقق من أن شيفرتك والتوثيق والاختبارات متوافقة قبل الإصدار.
- كيف تبني للإنتاج، وما الذي يجب ضبطه على الخادم.
- ما الذي يجب مراجعته قبل أن تضع بيانات مستخدم حقيقي في النظام.

## بوابة الإصدار

قبل أي شيء يُنشر، شغّل الفحوص نفسها التي يشغّلها CI:

```bash
scripts/check.sh
```

يشغّل السكربت بالترتيب:

1. `cargo fmt --check`: التنسيق متسق.
2. `cargo clippy -- -D warnings`: تحذيرات المدقق أخطاء.
3. اختبارات حزمة OpenAPI نفسها.
4. `cargo test`: اختبارات ميزات التطبيق، بما فيها اختبارات التوثيق التي تقارن مستند OpenAPI بالمسارات الفعلية.
5. `laravel openapi:generate --check`: الملف `docs/openapi.json` المُثبّت في Git هو بالضبط ما تُنتجه الشيفرة.

إذا فشلت الخطوة 5، فلا تعدّل JSON يدوياً. شغّل `laravel openapi:generate`، ثم راجع الفرق (diff)، لأن الفرق هو التغيير الذي سيراه مستهلكو واجهتك البرمجية.

## إعدادات الإنتاج

قبل النشر، تحقق من أن:

- `APP_ENV` قيمته `production`؛
- `APP_DEBUG` قيمته `false`؛
- `APP_KEY` مضبوط وسري (يشفّر ملفات تعريف الارتباط والجلسات؛ وتدويره يحتاج خطوات تدوير المفاتيح في الإطار)؛
- `ADMIN_API_ENABLED` قيمته `true` فقط حيث يجب أن تكون واجهة الإدارة متاحة؛
- قاعدة البيانات هي المحرك نفسه الذي طورت عليه (PostgreSQL أو MySQL أو SQLite)، مع خطة للنسخ الاحتياطي.

تعيش الأسرار في بيئة الخادم أو في مخزن أسرار، لا في Git. ملف `.env` مخصص للتطوير المحلي.

## البناء والتشغيل

يعرض `installation.md` في الإطار خطوات الإنتاج:

```bash
npm run build
cargo run --release
```

ابنِ أصول الواجهة الأمامية أولاً، وأوقف خادم Vite للتطوير، ثم شغّل الملف التنفيذي للإصدار. وإذا استخدمت العرض من جهة الخادم (SSR) في Inertia، فابنِ بالأمر `npm run build:ssr` وشغّل عملية SSR بجانب التطبيق.

تستطيع أوامر `laravel` أن تعمل على الخادم أيضاً. شغّل الترحيلات كخطوة مقصودة، لا كأثر جانبي لبدء التطبيق:

```bash
laravel migrate
```

الترحيلات للأمام فقط، فخذ نسخة احتياطية لقاعدة البيانات قبل كل ترحيل يغيّر بيانات موجودة.

## العمال

عمال الطوابير عمليات منفصلة:

```bash
laravel queue:work
```

شغّلهم تحت مدير عمليات مثل systemd أو Supervisor. وأعد تشغيلهم بعد كل نشر حتى يحمّلوا الشيفرة الجديدة. ويجب أن تظهر المهمة العالقة أو الفاشلة في `failed_jobs`، لا أن تضيع بصمت.

## فحوص الصحة

يعرض المشروع مسار صحة عند `/up`، وهو مضبوط في `src/app.rs`. وجّه موازن الحمل أو مراقب التوفر إليه. يصف `features/health` README في المشروع ما يفحصه.

## التسجيل والأخطاء

تتحول الأخطاء على `/api/*` إلى غلاف JSON. لا تُعِد تفاصيل الأخطاء الداخلية إلى العملاء: سجّلها على الخادم بـ `tracing`، وأعد رسالة قصيرة. يشرح `logging.md` و`tracing.md` في الإطار المستويات والمخرجات.

## مراجعة الأمان

تقول وثائق المشروع نفسها إن مصادقته **حقيقية لكنها غير مدققة**. قبل الإطلاق مع مستخدمين حقيقيين، اعمل على هذه القائمة:

| المجال | السؤال الذي يجب الإجابة عنه |
| --- | --- |
| الدخول | هل تُقيَّد المحاولات الفاشلة لكل حساب ولكل عنوان IP؟ (`features/auth/README.md`، "Limits") |
| الرموز | هل رموز الوصول والتجديد طويلة العمر؟ ومن يستطيع إلغاءها؟ |
| كلمات المرور | هل رابط إعادة التعيين للاستخدام مرة واحدة وقصير العمر؟ |
| 2FA | ماذا يحدث عندما يفقد المستخدم الجهاز؟ وهل تُخزَّن رموز الاسترداد مجزّأة؟ |
| الصلاحيات | هل لكل إجراء إدارة اختبار يثبت أن المستخدم بلا الصلاحية يحصل على `403`؟ |
| المدخلات | هل تعلن كل بنية طلب من يحق له الإرسال، وهل أعمدة الترتيب مسموح بها فقط؟ |
| البيانات | هل تُخفى الحقول الشخصية عن ردود الواجهة البرمجية (`assert_json_missing_path`)؟ |
| الاعتماديات | هل تشغّل `cargo audit` أو ما يعادله قبل كل إصدار؟ |

اطلب من شخص غير المؤلف أن يراجع الإجابات. فالأمان يعتمد على العملية بقدر اعتماده على الشيفرة.

## ملاحظات الإصدار

انشر التغييرات المرئية للمستخدم فقط. اشرح ما يستطيع المستخدم فعله الآن، أو ما لم يعد يعمل. أبقِ التفاصيل الداخلية وإعادة الهيكلة وتفاصيل الحوادث خارج الملاحظات العامة، وضعها في سجل الفريق الخاص.

## المراقبة

بعد الإصدار راقب ثلاثة أشياء: معدل الأخطاء، وزمن الاستجابة لأبطأ نقاط النهاية، وطول طابور المهام. ارتفاع الطابور يعني عادةً عاملاً عالقاً أو بطيئاً. ويعرض `tracing.md` في الإطار كيف تصدّر التتبعات.

## جرّب بنفسك

1. شغّل `scripts/check.sh` على مورد الفئات من الفصل 18. وأصلح ما يبلغ عنه.
2. اكتب قائمتك الخاصة من خمسة أشياء يجب التحقق منها قبل أن يسجّل أول مستخدم حقيقي.
3. اضبط `APP_DEBUG=false` محلياً، وتحقق من أن رد الخطأ لم يعد يظهر تفاصيل داخلية.

## نقطة تحقق

1. ما الفرق بين `cargo test` و`scripts/check.sh`؟
2. لماذا يجب أخذ نسخة احتياطية لقاعدة البيانات قبل ترحيل للأمام فقط؟
3. لماذا لا يعني "الشيفرة مختبرة" أن "النظام آمن"؟

---

# الملحق أ: ورقة مرجعية سريعة، والقاموس، وإجابات نقاط التحقق

## ورقة مرجعية لـ Rust

```rust,snippet
let x = 5;                    // immutable
let mut y = 0;                // mutable
const MAX: u32 = 100;         // compile-time constant
let t: (i32, &str) = (1, "a");
let a: [i32; 3] = [1, 2, 3];

fn add(a: i32, b: i32) -> i32 { a + b }      // last expression is returned

let s2 = s1;                  // move (s1 is no longer valid for String)
let s3 = s1.clone();          // deep copy
fn read(s: &String) {}        // shared borrow: many allowed
fn write(s: &mut String) {}   // exclusive borrow: one at a time

struct P { x: i32 }          // #[derive(Debug)] to print with {:?}
impl P { fn new() -> Self { Self { x: 0 } } fn get(&self) -> i32 { self.x } }

enum Shape { Circle(f64), Dot }
match shape { Shape::Circle(r) => r, Shape::Dot => 0.0 }   // must be exhaustive
if let Some(v) = maybe { }

fn parse(s: &str) -> Result<i32, ParseIntError> { let n = s.parse::<i32>()?; Ok(n) }
let v: Option<i32> = None; v.unwrap_or(0);

let v: Vec<i32> = vec![1, 2, 3];
let total: i32 = v.iter().filter(|x| **x > 1).map(|x| x * 2).sum();
let m: HashMap<String, u32> = HashMap::new();
*m.entry(key).or_insert(0) += 1;

trait Greet { fn hi(&self) -> String; }
fn show<T: Display>(t: T) {}  fn show2(t: &impl Greet) {}
let items: Vec<Box<dyn Greet>> = vec![];

let f = |x: i32| x + 1;       let g = move || println!("{name}");

std::thread::spawn(move || { });   // join with handle.join()
Arc::new(Mutex::new(0));           // shared mutable across threads

#[cfg(test)] mod tests { #[test] fn works() { assert_eq!(1 + 1, 2); } }
```

## ورقة مرجعية لـ Laravel for Rust

```bash
laravel new app --rust        # create a project
laravel dev                   # server + worker + frontend
laravel route:list -v         # routes with middleware
laravel make:migration create_things_table
laravel migrate
laravel admin:create --email you@example.com --name "Name"
laravel queue:work
laravel openapi:generate      # never edit docs/openapi.json by hand
scripts/check.sh              # the release gate
cargo test things             # tests whose name matches
```

```rust,laravel
route.get("/things/{thing}", things::show);      // model binding by URI segment
resource!(things::{index, show});                // selected actions only
route!(things::show, &thing)?;                   // link by handler

#[laravel::input(fills = Thing)]
#[validate(anyone)]
pub struct StoreThing { #[validate(required, max_length(255))] name: String }

pub async fn store(Valid(input): Valid<StoreThing>) -> laravel::Result<Created<ThingResource>>

let rows = Thing::query().filter(Thing::publish.eq(true)).get().await?;
create!(Thing { ..input }).await?;
update!(thing { ..input }).await?;

#[laravel::test]
async fn name(app: Application) -> laravel::Result<()> {
    app.get("/api/things").await.assert_ok();
    Ok(())
}
```

## القاموس

| English | المعنى |
| --- | --- |
| Borrow (`&`, `&mut`) | مرجع مؤقت إلى قيمة يملكها غيرك |
| Cargo | أداة البناء وإدارة الحزم في Rust |
| Closure | دالة بلا اسم تستطيع التقاط المتغيرات |
| Crate | وحدة ترجمة في Rust: ملف تنفيذي أو مكتبة |
| Drop | تحرير القيمة عندما يخرج مالكها من نطاقه |
| Enum | نوع يكون واحداً من عدة متغيرات، ويجوز أن يحمل كل متغير بيانات |
| Extractor | معامل في الـ handler يبنيه Laravel من الطلب |
| Factory | شيفرة تنشئ صفوف اختبار واقعية |
| Feature test | اختبار يرسل طلباً حقيقياً عبر التطبيق كله |
| Fill struct | بنية مدخلات تحفظ مباشرة في نموذج |
| Generic | نوع أو دالة معلّمة بأنواع أخرى |
| Iterator | تسلسل كسول من القيم يُعالج خطوة بخطوة |
| Lifetime | مدة الكود التي يكون فيها المرجع صالحاً |
| Migration | تغيير مرقّم للمخطط في قاعدة البيانات، للأمام فقط |
| Move | نقل الملكية إلى ربط آخر |
| Option | قيمة قد تكون `Some` أو `None` |
| Ownership | القاعدة التي تقول إن لكل قيمة مالكاً واحداً، وهو الذي يحررها |
| Queue | قائمة مهام في الخلفية تنتظر عاملاً |
| Result | قيمة هي `Ok` عند النجاح أو `Err` عند الفشل |
| Slice | عرض مستعار لجزء من مجموعة، مثل `&str` |
| Trait | مجموعة من الدوال يستطيع النوع تطبيقها، مثل الواجهة (interface) |
| Validation | فحص المدخلات مقابل القواعد قبل أن يعمل الـ handler |

## إجابات نقاط التحقق

**الفصل 1.** 1. يبني `cargo run` المشروع بإعداداته وتبعياته ثم يشغّله، أما `rustc` فيترجم ملفاً واحداً فقط. 2. يستخدم `{}` الصيغة المعروضة للنص المقروء، و`{:?}` صيغة Debug التي تُظهر البنية. 3. `main` نقطة الدخول التي يستدعيها نظام التشغيل.

**الفصل 2.** 1. يمنع التغييرات العرضية، وهي مصدر شائع للأخطاء. 2. يُنشئ الـ shadowing متغيراً جديداً ويجوز أن يغيّر نوعه، أما `mut` فيغيّر قيمة المتغير نفسه. 3. تُرجع الدالة `()` ويُبلغ المترجم عن عدم تطابق النوع.

**الفصل 3.** 1. لكل قيمة مالك واحد؛ ونهاية نطاق المالك تحرر القيمة؛ ويمكن نقل الملكية. 2. الأعداد الصحيحة من نوع `Copy`، فإسنادها ينسخ البتات. أما `String` فتملك ذاكرة الكومة، فإسنادها ينقل الملكية. 3. السماح بالاثنين معاً يسمح لقارئ أن يرى البيانات تتغير من تحته، وهذا يسبب أخطاء وسباقات بيانات.

**الفصل 4.** 1. الطريقة (method) تأخذ `self`؛ أما الدالة المرتبطة (associated function) فلا تأخذه وتُستدعى بـ `::`. 2. حتى يُعالج كل احتمال، ولا يُنسى متغير جديد. 3. عندما تهتم بمتغير واحد فقط وتريد شيفرة أقصر.

**الفصل 5.** 1. يستطيع `null` أن يُستخدم بالخطأ؛ أما `Option` فيُجبر البرنامج على معالجة الغياب. 2. يُعيد `Err` من الدالة الحالية. 3. في الاختبارات والأمثلة، أو عندما يكون الفشل خطأً في البرنامج لا يمكن التعافي منه؛ لا في معالجة الطلبات.

**الفصل 6.** 1. يمنحك `get` خياراً؛ أما `[]` فيفترض أن الفهرس موجود. 2. `String` مملوك وقابل للنمو؛ و`&str` مستعار. ومعاملات الدوال يجب أن تكون عادةً `&str`. 3. يجد الإدخال الخاص بـ `word`، ويضيف `0` إذا كان غائباً، ثم يزيد عدّاده بواحد.

**الفصل 7.** 1. السمة تصف السلوك؛ والمعامل العام (generic) مكان محجوز لنوع. 2. يخبر المترجم أن `T` يمكن طباعته بـ `{}`. 3. عندما تحتاج أنواعاً مختلفة في مجموعة واحدة، بتكلفة صغيرة وقت التشغيل.

**الفصل 8.** 1. لا يعمل شيء حتى يطلب مستهلك القيم. 2. المحوِّلات تُرجع مُكرِّرات جديدة؛ والمستهلكات تنتج قيمة نهائية. 3. لأن `filter` يستلم مرجعاً لكل عنصر، فتحتاج إلى إزالة مرجع أو مرجعين لمقارنته.

**الفصل 9.** 1. لا يستطيع المترجم أن يعرف من أي مدخل تستعير النتيجة، و`'a` يقول إن النتيجة لا تعيش أطول من المدخلات. 2. عندما يتشارك عدة مالكين قيمة في خيط واحد؛ أما `Box` فله مالك واحد. 3. يجعل `pub` العنصر مرئياً خارج وحدته؛ والعناصر الخاصة مخفية.

**الفصل 10.** 1. بدون `move` قد يعيش الـ thread أطول من المتغير المستعار. 2. يستخدم `Arc` عداً ذرياً وهو آمن عبر الـ threads؛ أما `Rc` فليس كذلك. 3. الحجب يوقف كل المهام الأخرى على ذلك الـ thread.

**الفصل 11.** 1. Axum وTokio. 2. الـ handler يعالج تبادل HTTP؛ والـ action تنجز عمل المجال. 3. وثائق Markdown التي يحملها الإطار للإصدار الدقيق.

**الفصل 12.** 1. يُرجع `404` ولا يعمل الـ handler. 2. لأنه يقرأ الجسم، والجسم يُقرأ مرة واحدة فقط. 3. إذا تغيّر الـ URI، يجد المترجم الروابط المكسورة؛ أما الروابط النصية فتفشل بصمت.

**الفصل 13.** 1. حتى يكون لكل طلب قاعدة واضحة تحدد من يحق له الإرسال. 2. طلب الإنشاء يحتاج حقوله المطلوبة؛ وطلب التحديث يستخدم `Sometimes<T>` فتحتفظ الحقول الغائبة بقيمها. 3. نوعه يرفض الأعداد السالبة أصلاً.

**الفصل 14.** 1. حتى لا يُعاد كتابة تاريخ المخطط، ولا يضيع أي بيانات بسبب التراجع. 2. الحقل الموسوم بـ `#[default]` يجوز حذفه ويستلم القيمة الافتراضية لقاعدة البيانات. 3. بدونه قد تتداخل الصفحات أو تُتخطى صفوف عند تساوي القيم.

**الفصل 15.** 1. حتى لا تكشف قاعدة بيانات مسرّبة رموزاً فعّالة. 2. يعني `401` أنك غير مصادق عليك (لا رمز صالح)؛ ويعني `403` أنك مصادَق عليك لكنك غير مسموح لك. 3. هو مفتاح لإغلاق الواجهة كلها، وليس فحصاً لهوية المتصل.

**الفصل 16.** 1. تُسلسَل المهام وتعمل في عملية أخرى، فلا تنتقل الاتصالات الحية معها. 2. يُسقط العامل المهمة دون تشغيلها. 3. المهمة عمل ينجزه عامل؛ والحدث إعلان بأن شيئاً وقع، وقد يتفاعل معه المستمعون.

**الفصل 17.** 1. يشغّل خط الطلب كاملاً، بما فيه التوجيه والوسطاء ومعالجة الأخطاء. 2. الحقل الذي يجب أن يكون مخفياً مشكلة أمنية إذا تسرّب. 3. حتى تتحكم الاختبارات في الزمن وتتحقق من انتهاء الصلاحية دون انتظار.

**الفصل 18.** 1. المسار والوسيط، ثم الاستخراج والتحقق، ثم الـ handler، ثم الـ action، ثم المورد والغلاف. 2. حتى تعتمد الـ action على بيانات مُتحقَّق منها ومنمّطة فقط، ويمكن اختبارها دون HTTP. 3. التعديل اليدوي يبتعد عن الشيفرة؛ والمولّد يبقيه متزامناً، والاختبارات تتحقق من ذلك.

**الفصل 19.** 1. يشغّل `cargo test` اختبارات التطبيق؛ ويشغّل `scripts/check.sh` التنسيق والتدقيق والاختبارات وفحص التوثيق. 2. الترحيلات للأمام فقط، لذلك تكون النسخة الاحتياطية الطريقة الوحيدة للعودة من تغيير سيئ على بيانات حية. 3. تُظهر الاختبارات السلوك المتوقع؛ أما الأمان فيعتمد أيضاً على مراجعة التهديدات والإعدادات والعملية.

---

# الملحق ب: العمل على هذا المشروع

هذا الملحق دليل ميداني لمشروع **laravel-rust-base**. اقرأه مرة واحدة قبل أول تغيير لك، ثم أبقه مفتوحاً وأنت تعمل. يغطي البنية، وسير العمل اليومي، وطريقة خطوة بخطوة لإضافة ميزة، مع مثال محلول تستطيع تنفيذه.

## 1. الصورة الكبيرة

المشروع تطبيق Laravel for Rust مع واجهة أمامية من Inertia وReact. وتتبع واجهته الخلفية نمطاً واحداً، مستعاراً من مشروع AromaCare بلغة PHP:

```text
request → route → middleware → handler → action → model
                                          ↓
                       request struct (input) · filter (lists)
                       resource (JSON out) · docs (OpenAPI) · tests
```

لكل طبقة وظيفة واحدة:

| الطبقة | المجلد | وظيفتها |
| --- | --- | --- |
| المسار (Route) | `src/routes/api.rs` | يربط الرابط والطريقة بالـ handler. يسرد الـ URIs ولا شيء آخر. |
| الوسيط (Middleware) | `src/http/middleware/` | يفحص أشياء قبل الـ handler: مفتاح الإيقاف، ورمز الدخول، والمدير، والصلاحية. |
| الطلب (Request) | `src/http/requests/admin/` | يصف المدخلات ويتحقق منها. |
| الـ Handler | `src/http/handlers/api/` | يقرأ مدخلات مُنمطة، ويستدعي action واحدة، ويعيد الرد. يبقى قصيراً. |
| الـ Action | `src/actions/` | العمل الحقيقي: الاستعلامات والقواعد والآثار الجانبية. دوال async عادية. |
| النموذج (Model) | `src/models/` | جدول كبنية Rust، ومعه مصنعه في الملف نفسه. |
| الفلتر (Filter) | `src/http/query_filter/` | يحوّل `?search=&sort=&limit=` إلى استعلام قاعدة بيانات آمن. |
| المورد (Resource) | `src/http/resources/` | يقرر أي الحقول تخرج من الواجهة، وبأي شكل. |
| الغلاف (Envelope) | `src/http/api_base/` | يغلف كل رد بالشكل `{ success, message, data }`. |
| التوثيق (Docs) | `src/http/handlers/api/openapi/` و`src/http/docs/` | يصف الواجهة لـ OpenAPI. ملف JSON يُولَّد ولا يُكتب يدوياً أبداً. |
| الاختبارات (Tests) | `tests/` | ترسل طلبات حقيقية عبر المكدس كله. |

القاعدة التي تحفظ هذا كله: **الـ handlers تبقى نحيفة، والـ actions تنجز العمل، والتوثيق المولَّد والاختبارات يتحققان من أن الطبقات متفقة.**

## 2. أين يعيش كل شيء

```text
laravel-rust-base/
├── src/
│   ├── app.rs                 configuration: routes, middleware, errors, migrations
│   ├── lib.rs                 declares every module (a file not declared here is ignored!)
│   ├── routes/                api.rs (the /api routes), web.rs, channels.rs
│   ├── http/
│   │   ├── handlers/api/      website and admin handlers, plus openapi/ (docs modules)
│   │   ├── requests/admin/    store and update input structs
│   │   ├── resources/         JSON shapes (admin and website/)
│   │   ├── query_filter/      filters, sorting, catalog.rs (list of all filters)
│   │   ├── middleware/        admin_api.rs (permission checks), locale.rs
│   │   ├── api_base/          the response envelope
│   │   └── docs/              OpenAPI schemas and shared parameters
│   ├── actions/               domain work, one file per resource
│   ├── models/                one file per model: model, factory, policy
│   ├── constant/              permission sections, roles, serialized groups
│   ├── exceptions/            error envelope
│   ├── i18n/                  languages
│   ├── console/               artisan-style commands (admin:create, install, openapi:generate)
│   └── config/                configuration structs
├── database/migrations/       forward-only schema changes
├── lang/en.json, ar.json      every API message, in both languages
├── features/                  one README per feature: what it does, how to remove it
├── docs/                      the project's own guides (read 03-adding-a-resource.md)
├── crates/api_openapi/        a small private library that builds the OpenAPI document
├── tests/                     feature tests (examples.rs, admin_auth.rs, docs.rs, ...)
└── scripts/check.sh           the release gate: formatting, linting, tests, docs check
```

مجلدان يستحقان انتباهاً خاصاً:

- **`features/`** يشرح كل مجال اختياري. إذا أردت أن تعرف كيف تعمل المصادقة، فاقرأ `features/auth/README.md` قبل الشيفرة.
- **`docs/03-adding-a-resource.md`** هو قائمة المراجعة الرسمية لكل مورد جديد. هذا الملحق يلخّصها، والأصل هو المرجع.

## 3. وثائق الإطار

يأتي Laravel for Rust بتوثيقه الخاص، المطابق للإصدار الدقيق الذي يستخدمه المشروع (0.1.4). اعثر عليه بالأمر:

```bash
cargo metadata --format-version 1 --offline \
  | python3 -c "import json,sys; [print(p['manifest_path'].rsplit('/',1)[0]+'/docs') for p in json.load(sys.stdin)['packages'] if p['name']=='laravel-rust']"
```

افتح `documentation.md` في ذلك المجلد لترى فهرس المحتويات. ابحث عن الواجهة هناك قبل أن تستخدمها. ولا تخمّن واجهة إطار من PHP Laravel أو من إطار Rust آخر أبداً.

## 4. سير العمل اليومي

اتبع هذه الحلقة في كل تغيير:

1. **اسحب آخر الشيفرة** وتحقق من الفرع: `git status` ثم `git pull`.
2. **شغّل التطبيق**: `laravel dev`. يشغّل الخادم وعامل الطابور والواجهة الأمامية. افتح `http://127.0.0.1:8000`.
3. **اقرأ قبل أن تكتب**: ابحث عن ملف مشابه (مثل `examples`) وانسخ نمطه.
4. **غيّر شيئاً واحداً في كل مرة.** الخطوات الصغيرة تجعل الأخطاء سهلة الإيجاد.
5. **شغّل الفحوص السريعة** أثناء عملك: `cargo test <name>` يشغّل الاختبارات التي يطابق اسمها فقط.
6. **شغّل البوابة** قبل أن تنتهي: `scripts/check.sh`. يجب أن ينتهي بـ `All checks passed.`
7. **أعد توليد التوثيق** عندما تغيّر واجهة برمجية: `laravel openapi:generate`، ثم راجع الفرق في `docs/openapi.json`.
8. **اسأل قبل الإيداع (commit) أو الدفع (push).** لا تودع ولا تدفع إلا عندما يطلب المالك ذلك.

### الأوامر التي ستستخدمها

تتبع الأوامر في هذا الكتاب لوحة الألوان من المقدمة: اسم الأمر أزرق مخضر، وكلمة الفعل لها لونها الخاص، والأسماء التي تختارها برتقالية.

```bash
laravel new my-app --rust         # create a project
laravel dev                       # run server, worker and frontend
laravel route:list -v             # list routes with their middleware
laravel make:migration create_tags_table
laravel migrate                   # apply new migrations
laravel openapi:generate          # rebuild docs/openapi.json
laravel admin:create --email you@example.com --name "Your Name"
cargo test tags                   # run tests whose name contains "tags"
cargo fmt                         # format Rust code
cargo clippy --all-targets        # lint Rust code
scripts/check.sh                  # the full gate
```

## 5. كيف تضيف ميزة جديدة

استخدم هذا الترتيب في كل مرة. يصلح لمورد جديد، أو حقل جديد، أو نقطة نهاية جديدة.

| الخطوة | السؤال الذي تجيب عنه | أين |
| --- | --- | --- |
| 1 | ما البيانات التي تُخزَّن؟ | خطط للجدول: الأسماء والأنواع، والمطلوب، والفريد |
| 2 | ماذا يرسل المستخدمون ويستقبلون؟ | خطط للطلب وحقول المورد |
| 3 | أي صلاحية تتحكم فيها؟ | `src/constant/permission_type.rs` |
| 4 | هل توجد ميزة مشابهة لأنسخها؟ | `examples` هو المورد المرجعي |
| 5 | هل هي إجراء CRUD قياسي؟ | إذا لم تكن كذلك، فأنشئ وحدة مورد فرعي، ولا تضف فعلاً مخصصاً إلى handler موجود |
| 6 | هل يصف اختبار القاعدة؟ | اكتب الاختبار قبل الكود أو معه |
| 7 | هل يتطابق التوثيق؟ | `docs/openapi.json` عبر المولّد |
| 8 | هل تمر البوابة؟ | `scripts/check.sh` |

## 6. جرّب بنفسك: أضف مورد `Tag`

هذا المثال يضيف مورداً صغيراً اسمه **Tags** بحقل واحد هو `name`. يلمس كل طبقة مرة واحدة. نفّذه بالترتيب.

**الخطوة 1. أنشئ الترحيل.**

```bash
laravel make:migration create_tags_table
```

افتح الملف الجديد في `database/migrations/` واكتب:

```rust,laravel
use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("tags", |table| {
            table.id();
            table.string("name").unique();
            table.timestamps();
        })
        .await
}
```

شغّل `laravel migrate`.

**الخطوة 2. أنشئ النموذج.** أنشئ `src/models/tag.rs` وانسخ شكل `src/models/example.rs`:

```rust,laravel
use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Tag {
    pub id: i64,
    pub name: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
```

صدّره في `src/models/mod.rs` بـ `mod tag;` و`pub use tag::Tag;`.

**الخطوة 3. أنشئ الطلب.** أنشئ `src/http/requests/admin/tag_request.rs`:

```rust,laravel
use laravel::prelude::*;

use crate::models::Tag;

#[laravel::input(fills = Tag)]
#[validate(anyone)]
pub struct StoreTagRequest {
    #[validate(required, max_length(100), unique(Tag::name))]
    pub name: String,
}
```

صدّره من `src/http/requests/admin/mod.rs`.

**الخطوة 4. أنشئ الـ action.** أنشئ `src/actions/tags.rs`:

```rust,laravel
use laravel::model::create;
use laravel::prelude::*;

use crate::http::requests::admin::StoreTagRequest;
use crate::models::Tag;

pub async fn store(input: StoreTagRequest) -> laravel::Result<Tag> {
    create!(Tag { ..input }).await
}
```

صرّح بـ `pub mod tags;` في `src/actions/mod.rs`.

**الخطوة 5. أنشئ الـ handler.** أنشئ `src/http/handlers/api/admin/tags.rs`، وصرّح به في `src/http/handlers/api/admin/mod.rs`:

```rust,laravel
use laravel::http::Created;
use laravel::prelude::*;

use crate::actions;
use crate::http::requests::admin::StoreTagRequest;
use crate::models::Tag;

pub async fn store(Valid(input): Valid<StoreTagRequest>) -> laravel::Result<Created<Tag>> {
    let tag = actions::tags::store(input).await?;

    Ok(Created(tag))
}
```

قاعدة المشروع أن كل رد يمر عبر غلاف ومورد. ونوع الرد `Created` يأتي من `responses.md` في الإطار ("Created and no content")؛ تحقق من شكله الدقيق هناك. في النسخة الأولى يكفي إعادة النموذج لتتعلم التدفق. وقبل إصدار المشروع أضف `TagResource` في `src/http/resources/`، كما يُظهر `example_resource.rs`.

**الخطوة 6. أضف المسار.** في `src/routes/api.rs`، داخل مجموعة الإدارة، أضف المسار بجانب موارد الإدارة الأخرى. احتفظ بالصلاحيات على كل إجراء كما يفعل الكود الموجود. ثم تحقق:

```bash
laravel route:list --path=tags
```

**الخطوة 7. اكتب الاختبار.** أنشئ `tests/tags.rs`:

```rust,laravel
use app::models::Tag;
use laravel::testing::prelude::*;

#[laravel::test]
async fn an_admin_can_create_a_tag(app: Application) -> laravel::Result<()> {
    app.post("/api/admin/tags")
        .acting_as(&app::testing::super_admin().await?)
        .json(json!({ "name": "rust" }))
        .await
        .assert_created();

    Ok(())
}

#[laravel::test]
async fn a_tag_name_is_required(app: Application) -> laravel::Result<()> {
    app.post("/api/admin/tags")
        .acting_as(&app::testing::super_admin().await?)
        .json(json!({}))
        .await
        .assert_unprocessable();

    Ok(())
}
```

شغّله:

```bash
cargo test tags
```

إذا فشل اختبار، اقرأ الرسالة. تذكر الرمز الذي حصلت عليه والرمز الذي كنت تتوقعه.

**الخطوة 8. شغّل البوابة.** عندما تنجح الاختبارات:

```bash
scripts/check.sh
```

مسار إدارة جديد بلا توثيق OpenAPI يجعل اختبارات التوثيق تفشل. وهذه شبكة الأمان وهي تعمل. أكمل التوثيق في `src/http/handlers/api/openapi/` (انسخ `examples.rs`)، وسجّل الوحدة في `modules()`، ثم شغّل `laravel openapi:generate` والفحص مرة أخرى.

## 7. جرّب بنفسك: أضف حقلاً إلى مورد موجود

إضافة حقل هي التغيير الأكثر شيوعاً. يضيف هذا المثال حقل `subtitle` إلى `examples`.

1. **الترحيل**: `laravel make:migration add_subtitle_to_examples_table`. اكتب ترحيلاً جديداً يضيف العمود. لا تعدّل ترحيلاً قديماً سبق تنفيذه أبداً؛ فقاعدة الإطار أنه للأمام فقط.
2. **النموذج**: أضف `pub subtitle: Option<String>,` إلى `src/models/example.rs`. الحقول الاختيارية تكون `Option`.
3. **الطلب**: أضف الحقل إلى `StoreExampleRequest` و`UpdateExampleRequest` في `src/http/requests/admin/example_request.rs`، مع قواعد إن لزم.
4. **المورد**: أضفه إلى موارد الإدارة والموقع، `src/http/resources/example_resource.rs` و`website/example_resource.rs`.
5. **اللغة**: أضف اسم الحقل تحت `attributes` في `lang/en.json` و`lang/ar.json`.
6. **الاختبار**: أضف تأكيداً في `tests/examples.rs` بأن الحقل يُعاد.
7. **التوثيق**: أضف الخاصية إلى المخطط في `src/http/docs/schemas/example.rs`، ثم شغّل `laravel openapi:generate`.
8. **البوابة**: `scripts/check.sh`.

## 8. أخطاء شائعة وكيف تصلحها

| العَرَض | السبب المحتمل | الإصلاح |
| --- | --- | --- |
| ملفك يُتجاهل؛ ولا يحدث شيء | الوحدة غير مصرّح بها في `mod.rs` أو `lib.rs` الأب | أضف `pub mod` أو `mod` |
| "this function can't handle requests" | معامل قراءة الجسم ليس الأخير | انقل `Valid<T>` إلى الآخر، أو أضف `#[debug_handler]` |
| `route:list` لا يعرض مسارك | أُضيف المسار خارج المجموعة المسجلة | افحص `src/routes/api.rs` |
| يفشل اختبار التوثيق بعد مسار جديد | المسار بلا وحدة OpenAPI | سجّله في `modules()`، ثم أعد التوليد |
| 422 برسالة غير متوقعة | مفتاح الترجمة مفقود | أضفه إلى `lang/en.json` و`lang/ar.json` معاً |
| المدير يحصل على 403 | الصلاحية مفقودة | امنح الدور `MANAGE_<SECTION>` أو الصلاحية المحددة |
| يفشل `scripts/check.sh` في `fmt` | التنسيق | شغّل `cargo fmt` ثم افحص مرة أخرى |
| الاختبارات تمر لكن التطبيق يتصرف بشكل مختلف | الاختبار استخدم زيفاً أو حالة مصنع تختلف عن الإنتاج | اقرأ إعداد الاختبار وبيانات البذر |

## 9. قائمة المراجعة قبل أن تقول "تم"

- [ ] التغيير يتبع نمطاً موجوداً، من `examples` أو من التوثيق.
- [ ] كل وحدة جديدة مصرّح بها.
- [ ] لكل إجراء إدارة صلاحية واختبار `403`.
- [ ] كل حقل جديد في ملفي اللغة معاً.
- [ ] تم تشغيل `laravel openapi:generate`، وتمت مراجعة الفرق.
- [ ] ينتهي `scripts/check.sh` بـ `All checks passed.`
- [ ] سألت المالك قبل الإيداع أو الدفع.

## 10. إلى أين تذهب بعد ذلك

- اقرأ `features/auth/README.md` قبل أن تلمس تسجيل الدخول أو الرموز أو الصلاحيات. هذه المجالات حقيقية لكنها غير مدققة.
- اقرأ `docs/07-conventions.md` لقواعد التسمية.
- اقرأ `docs/08-testing.md` لمعرفة كيف تُنظم الاختبارات.
- اقرأ `documentation.md` في وثائق الإطار عندما تكون واجهة غير واضحة.

---

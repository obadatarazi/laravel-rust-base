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

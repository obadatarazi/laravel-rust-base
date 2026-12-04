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

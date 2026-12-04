use laravel::mail::Mailable;

#[derive(Mailable)]
#[mail(subject = "New example: {title}")]
pub struct ExampleCreated {
    pub id: i64,
    pub title: String,
}

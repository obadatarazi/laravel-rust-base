use crate::contracts::EmailFactory;
use crate::mail::ExampleCreated;
use crate::models::Example;

pub struct SendExampleCreatedEmailFactory;

impl EmailFactory for SendExampleCreatedEmailFactory {
    type Data = Example;
    type Mail = ExampleCreated;

    fn create_email(&self, example: Example) -> ExampleCreated {
        ExampleCreated {
            id: example.id,
            title: example.title,
        }
    }
}

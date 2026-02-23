use teloxide::prelude::*;
use teloxide::utils::command::BotCommands;
use std::fs;


#[derive(BotCommands, Clone)]
#[command(rename_rule = "lowercase", description = "Я понимаю следующие команды")]
enum Command {
    #[command(description = "список всех команд")]
    Help,
    #[command(description = "твои текущие параметры")]
    Me,
    #[command(description = "записать новый вес")]
    Weight(f64),
}

#[tokio::main]
async fn main() {
    let bot = Bot::from_env();

    println!("бот с командами запущен . . . ");
    Command::repl(bot, answer).await;
}

async fn answer(bot: Bot, msg: Message, cmd : Command) -> ResponseResult<()> {
    match cmd {
        Command::Help => {
            bot.send_message(msg.chat.id, Command::descriptions().to_string()).await?;
        }
        Command::Me => {
            let weight = fs::read_to_string("weight.txt").unwrap_or_else(|_| "не записан".to_string());
            let report = format!(
                "твои данные:\n рост 183 см\n вес 97 кг\n цель 88 кг"
            );
            bot.send_message(msg.chat.id, report).await?;
        }
        Command::Weight(new_weight) => {
            if let Err(_) = fs::write("weight.txt", new_weight.to_string()) {
                bot.send_message(msg.chat.id, "err").await?;
            } else {
                bot.send_message(msg.chat.id, format!("записал! {} кг. keep going!", new_weight)).await?;
            }

        }
    };

    Ok(())
}
use serenity::model::id::UserId;
use serenity::prelude::Context;

pub async fn resolve_is_bot(ctx: &Context, user_id: UserId) -> Option<bool> {
    if let Some(user) = ctx.cache.user(user_id) {
        return Some(user.bot);
    }

    user_id
        .to_user(ctx)
        .await
        .map_or_else(|_error| None, |user| Some(user.bot))
}

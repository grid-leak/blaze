use crate::{models::user_sessions::ValidateSessionKey, packet::Packet, session::SessionLink};

pub async fn update_network_info(session: &SessionLink, packet: &Packet) -> Packet {
    let user = match session.data.get_user() {
        Some(user) => user,
        None => {
            println!("update_network_info: no user in session");
            return Packet::error(packet, 1);
        }
    };

    let reply = Packet::reply_empty(packet);
    session.tx.notify(reply);

    Packet::notification(30722, 1, ValidateSessionKey { user })
}

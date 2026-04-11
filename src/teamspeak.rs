use crate::ui;
use futures::StreamExt as _;
use thiserror::Error;
use tsclientlib::{
    ConnectOptions, Connection, InMessage, OutCommandExt as _, StreamItem,
    events::{Event, PropertyId, PropertyValue},
};

#[derive(Debug, Error)]
pub enum Error {
    #[error("ui channel closed")]
    ChannelClosed,

    #[error("connection error: {0}")]
    Connection(#[from] tsclientlib::Error),
}

pub struct Teamspeak {
    conn: Connection,
    ui_channel: relm4::Sender<ui::Input>,
}

impl Teamspeak {
    pub async fn start(
        options: ConnectOptions,
        ui_channel: relm4::Sender<ui::Input>,
    ) -> Result<(), Error> {
        let conn = options.connect()?;

        let mut ts = Teamspeak { conn, ui_channel };

        ts.event_loop().await
    }

    async fn event_loop(&mut self) -> Result<(), Error> {
        let mut connected = false;

        loop {
            let next_event = self.conn.events().next().await;

            match next_event {
                Some(Ok(ev)) => {
                    if !connected && is_connection_event(&ev) {
                        self.send_ui(ui::Input::Connected)?;

                        glib::g_info!("Tsundora", "connected to TeamSpeak server");

                        connected = true;
                    }

                    self.handle_event(ev)?;
                }
                Some(Err(e)) => return Err(Error::Connection(e)),
                None => break,
            }
        }

        Ok(())
    }

    fn send_ui(&self, msg: ui::Input) -> Result<(), Error> {
        self.ui_channel.send(msg).map_err(|_| Error::ChannelClosed)
    }

    #[allow(unused_variables)]
    fn handle_event(&mut self, ev: StreamItem) -> Result<(), Error> {
        glib::g_message!("Tsundora", "message: {:?}", &ev);

        match ev {
            StreamItem::BookEvents(events) => {
                for ev in events {
                    match ev {
                        Event::PropertyAdded { id, invoker, extra } => match id {
                            PropertyId::Client(id) => {
                                let state = self.conn.get_state()?;

                                if let Some(client) = state.clients.get(&id) {
                                    glib::g_message!("Tsundora", "add user {}", &id);
                                    self.send_ui(ui::Input::AddUser(client.clone()))?;
                                }
                            }
                            _ => {}
                        },
                        Event::PropertyChanged {
                            id,
                            old,
                            invoker,
                            extra,
                        } => {}
                        Event::PropertyRemoved {
                            id,
                            old,
                            invoker,
                            extra,
                        } => match old {
                            PropertyValue::Client(client) => {
                                self.send_ui(ui::Input::RemoveUser(client.channel, client.id))?;
                            }
                            _ => {}
                        },
                        Event::Message {
                            target,
                            invoker,
                            message,
                        } => {}
                    }
                }

                Ok(())
            }
            StreamItem::MessageEvent(in_message) => match in_message {
                InMessage::ChannelListFinished(_) => {
                    let state = self.conn.get_state()?;

                    self.send_ui(ui::Input::ChannelList(state.channels.clone()))?;

                    for user in state.clients.values() {
                        glib::g_message!("Tsundora", "user: {:?}", user);
                        self.send_ui(ui::Input::AddUser(user.clone()))?;
                    }

                    state.server.set_subscribed(true).send(&mut self.conn)?;

                    Ok(())
                }
                InMessage::ChannelChanged(_) => Ok(()),
                InMessage::ChannelDescriptionChanged(in_channel_description_changed) => Ok(()),
                InMessage::ChannelList(in_channel_list) => Ok(()),
                InMessage::ChannelMoved(in_channel_moved) => Ok(()),
                InMessage::ChannelPasswordChanged(in_channel_password_changed) => Ok(()),
                InMessage::ChannelPermissionHints(in_channel_permission_hints) => Ok(()),
                InMessage::ChannelSubscribed(in_channel_subscribed) => Ok(()),
                InMessage::ChannelUnsubscribed(in_channel_unsubscribed) => Ok(()),
                InMessage::ClientChannelGroupChanged(in_client_channel_group_changed) => Ok(()),
                InMessage::ClientChatClosed(in_client_chat_closed) => Ok(()),
                InMessage::ClientChatComposing(in_client_chat_composing) => Ok(()),
                InMessage::ClientConnectionInfo(in_client_connection_info) => Ok(()),
                InMessage::ClientConnectionInfoUpdateRequest(
                    in_client_connection_info_update_request,
                ) => Ok(()),
                InMessage::ClientEnterView(in_client_enter_view) => Ok(()),
                InMessage::ClientLeftView(in_client_left_view) => Ok(()),
                InMessage::ClientMoved(in_client_moved) => Ok(()),
                InMessage::ClientNeededPermissions(in_client_needed_permissions) => Ok(()),
                InMessage::ClientPermissionHints(in_client_permission_hints) => Ok(()),
                InMessage::ClientServerGroupAdded(in_client_server_group_added) => Ok(()),
                InMessage::ClientServerGroupRemoved(in_client_server_group_removed) => Ok(()),
                InMessage::ClientUpdated(in_client_updated) => Ok(()),
                InMessage::CommandError(in_command_error) => Ok(()),
                InMessage::FileListFinished(in_file_list_finished) => Ok(()),
                InMessage::FiletransferStatus(in_filetransfer_status) => Ok(()),
                InMessage::InitIvExpand(in_init_iv_expand) => Ok(()),
                InMessage::InitIvExpand2(in_init_iv_expand2) => Ok(()),
                InMessage::InitServer(in_init_server) => Ok(()),
                InMessage::PluginCommand(in_plugin_command) => Ok(()),
                InMessage::ServerEdited(in_server_edited) => Ok(()),
                InMessage::ServerTempPasswordList(in_server_temp_password_list) => Ok(()),
                InMessage::ServerUpdated(in_server_updated) => Ok(()),
                InMessage::TokenUsed(in_token_used) => Ok(()),
                InMessage::ChannelEditedLow(in_channel_edited_low) => Ok(()),
                InMessage::ClientPoke(in_client_poke) => Ok(()),
                InMessage::ChannelCreateResponse(in_channel_create_response) => Ok(()),
                InMessage::ChannelInfoResponse(in_channel_info_response) => Ok(()),
                InMessage::ChannelListResponse(in_channel_list_response) => Ok(()),
                InMessage::ChannelFind(in_channel_find) => Ok(()),
                InMessage::ClientList(in_client_list) => Ok(()),
                InMessage::ClientDbInfo(in_client_db_info) => Ok(()),
                InMessage::ClientInfo(in_client_info) => Ok(()),
                InMessage::ServerListResponse(in_server_list_response) => Ok(()),
                InMessage::ServerGroupAddResponse(in_server_group_add_response) => Ok(()),
                InMessage::WhoAmI(x) => Ok(()),
                InMessage::BanList(in_ban_list) => Ok(()),
                InMessage::ChannelClientPermList(in_channel_client_perm_list) => Ok(()),
                InMessage::ChannelCreated(in_channel_created) => Ok(()),
                InMessage::ChannelDeleted(in_channel_deleted) => Ok(()),
                InMessage::ChannelEdited(in_channel_edited) => Ok(()),
                InMessage::ChannelGroupClientList(in_channel_group_client_list) => Ok(()),
                InMessage::ChannelGroupList(in_channel_group_list) => Ok(()),
                InMessage::ChannelGroupPermList(in_channel_group_perm_list) => Ok(()),
                InMessage::ChannelPermList(in_channel_perm_list) => Ok(()),
                InMessage::ClientDbFind(in_client_db_find) => Ok(()),
                InMessage::ClientDbIdFromUid(in_client_db_id_from_uid) => Ok(()),
                InMessage::ClientDbList(in_client_db_list) => Ok(()),
                InMessage::ClientIds(in_client_ids) => Ok(()),
                InMessage::ClientNameFromDbId(in_client_name_from_db_id) => Ok(()),
                InMessage::ClientNameFromUid(in_client_name_from_uid) => Ok(()),
                InMessage::ClientUidFromClid(in_client_uid_from_clid) => Ok(()),
                InMessage::ClientPermList(in_client_perm_list) => Ok(()),
                InMessage::ClientSetServerQueryLogin(in_client_set_server_query_login) => Ok(()),
                InMessage::ComplainList(in_complain_list) => Ok(()),
                InMessage::FileDownload(in_file_download) => Ok(()),
                InMessage::FileInfo(in_file_info) => Ok(()),
                InMessage::FileList(in_file_list) => Ok(()),
                InMessage::Filetransfer(in_filetransfer) => Ok(()),
                InMessage::FileUpload(in_file_upload) => Ok(()),
                InMessage::OfflineMessage(in_offline_message) => Ok(()),
                InMessage::OfflineMessageList(in_offline_message_list) => Ok(()),
                InMessage::PermFind(in_perm_find) => Ok(()),
                InMessage::PermList(in_perm_list) => Ok(()),
                InMessage::PermOverview(in_perm_overview) => Ok(()),
                InMessage::ServerConnectionInfo(in_server_connection_info) => Ok(()),
                InMessage::ServerGroupClientList(in_server_group_client_list) => Ok(()),
                InMessage::ServerGroupList(in_server_group_list) => Ok(()),
                InMessage::ServerGroupPermList(in_server_group_perm_list) => Ok(()),
                InMessage::ServerGroupsByClientId(in_server_groups_by_client_id) => Ok(()),
                InMessage::ServerLog(in_server_log) => Ok(()),
                InMessage::TextMessage(in_text_message) => Ok(()),
                InMessage::TokenAdd(in_token_add) => Ok(()),
                InMessage::TokenList(in_token_list) => Ok(()),
                _ => Ok(()),
            },
            StreamItem::Audio(in_audio_buf) => Ok(()),
            StreamItem::IdentityLevelIncreasing(_) => Ok(()),
            StreamItem::IdentityLevelIncreased => Ok(()),
            StreamItem::DisconnectedTemporarily(temporary_disconnect_reason) => Ok(()),
            StreamItem::MessageResult(message_handle, _) => Ok(()),
            StreamItem::FileDownload(filetransfer_handle, file_download_result) => Ok(()),
            StreamItem::FileUpload(filetransfer_handle, file_upload_result) => Ok(()),
            StreamItem::FiletransferFailed(filetransfer_handle, error) => Ok(()),
            StreamItem::NetworkStatsUpdated => Ok(()),
            StreamItem::AudioChange(audio_event) => Ok(()),
        }
    }
}

fn is_connection_event(ev: &StreamItem) -> bool {
    match ev {
        StreamItem::BookEvents(evs) => {
            for ev in evs {
                match ev {
                    Event::PropertyAdded {
                        id: PropertyId::Server,
                        ..
                    } => return true,
                    _ => {}
                }
            }

            false
        }
        _ => false,
    }
}

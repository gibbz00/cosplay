pub mod wl_display {
    #[allow(clippy::doc_lazy_continuation)]
    /// Core global object.
    ///
    /// The core global object.  This is a special singleton object.  It
    /// is used for internal Wayland protocol features.
    pub struct WlDisplay;
    impl ::cosplay_codec::Interface for WlDisplay {
        const NAME: &str = "wl_display";
        const VERSION: u32 = 1u32;
        const FROZEN: bool = false;
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Asynchronous roundtrip.
    ///
    /// The sync request asks the server to emit the 'done' event
    /// on the returned wl_callback object.  Since requests are
    /// handled in-order and events are delivered in-order, this can
    /// be used as a barrier to ensure all previous requests and the
    /// resulting events have been handled.
    ///
    /// The object returned by this request will be destroyed by the
    /// compositor after the callback is fired and as such the client must not
    /// attempt to use it after that point.
    ///
    /// The callback_data passed in the callback is undefined and should be ignored.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Sync {
        #[allow(clippy::doc_lazy_continuation)]
        /// Callback object for the sync request.
        pub callback: ::cosplay_codec::ObjectId<crate::wl_callback::WlCallback>,
    }
    impl ::cosplay_codec::Message for Sync {
        type Interface = WlDisplay;
        const OP_CODE: u16 = 0u16;
        const NAME: &str = "sync";
    }
    impl ::cosplay_codec::EncodeMessage for Sync {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.callback, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for Sync {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                callback: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Get global registry object.
    ///
    /// This request creates a registry object that allows the client
    /// to list and bind the global objects available from the
    /// compositor.
    ///
    /// It should be noted that the server side resources consumed in
    /// response to a get_registry request can only be released when the
    /// client disconnects, not when the client side proxy is destroyed.
    /// Therefore, clients should invoke get_registry as infrequently as
    /// possible to avoid wasting memory.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct GetRegistry {
        #[allow(clippy::doc_lazy_continuation)]
        /// Global registry object.
        pub registry: ::cosplay_codec::ObjectId<crate::wl_registry::WlRegistry>,
    }
    impl ::cosplay_codec::Message for GetRegistry {
        type Interface = WlDisplay;
        const OP_CODE: u16 = 1u16;
        const NAME: &str = "get_registry";
    }
    impl ::cosplay_codec::EncodeMessage for GetRegistry {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.registry, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for GetRegistry {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                registry: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[derive(Debug)]
    pub enum WlDisplayRequest {
        Sync(Sync),
        GetRegistry(GetRegistry),
    }
    impl ::cosplay_codec::Inbound<::cosplay_codec::Request> for WlDisplay {
        type Enum = WlDisplayRequest;
        fn from_opaque(
            message: ::cosplay_codec::OpaqueMessage,
        ) -> Result<Self::Enum, ::cosplay_codec::IntoInboundError> {
            #[allow(clippy::match_single_binding)]
            match message.opcode() {
                <Sync as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlDisplayRequest::Sync)
                        .map_err(::cosplay_codec::IntoInboundError::from_decode::<Sync>)
                }
                <GetRegistry as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlDisplayRequest::GetRegistry)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<GetRegistry>,
                        )
                }
                _ => Err(::cosplay_codec::IntoInboundError::UnknownOpcode(message)),
            }
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Fatal error event.
    ///
    /// The error event is sent out when a fatal (non-recoverable)
    /// error has occurred.  The object_id argument is the object
    /// where the error occurred, most often in response to a request
    /// to that object.  The code identifies the error and is defined
    /// by the object interface.  As such, each interface defines its
    /// own set of error codes.  The message is a brief description
    /// of the error, for (debugging) convenience.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Error {
        #[allow(clippy::doc_lazy_continuation)]
        /// Object where the error occurred.
        pub object_id: ::cosplay_codec::OpaqueObjectId,
        #[allow(clippy::doc_lazy_continuation)]
        /// Error code.
        pub code: u32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Error description.
        pub message: ::std::string::String,
    }
    impl ::cosplay_codec::Message for Error {
        type Interface = WlDisplay;
        const OP_CODE: u16 = 0u16;
        const NAME: &str = "error";
    }
    impl ::cosplay_codec::EncodeMessage for Error {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.object_id, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.code, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.message, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for Error {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                object_id: ::cosplay_codec::ParseArgument::parse(_bag)?,
                code: ::cosplay_codec::ParseArgument::parse(_bag)?,
                message: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Acknowledge object ID deletion.
    ///
    /// This event is used internally by the object ID management logic.
    ///
    /// When the server stops using an object created by the client, the server
    /// sends this event. In particular, after sending this event, the server
    /// will no longer send any events that contain the object as the receiver
    /// or as an argument.
    ///
    /// When the client receives this event, it knows that it can reuse the
    /// object ID.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct DeleteId {
        #[allow(clippy::doc_lazy_continuation)]
        /// Deleted object ID.
        pub id: u32,
    }
    impl ::cosplay_codec::Message for DeleteId {
        type Interface = WlDisplay;
        const OP_CODE: u16 = 1u16;
        const NAME: &str = "delete_id";
    }
    impl ::cosplay_codec::EncodeMessage for DeleteId {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.id, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for DeleteId {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                id: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[derive(Debug)]
    pub enum WlDisplayEvent {
        Error(Error),
        DeleteId(DeleteId),
    }
    impl ::cosplay_codec::Inbound<::cosplay_codec::Event> for WlDisplay {
        type Enum = WlDisplayEvent;
        fn from_opaque(
            message: ::cosplay_codec::OpaqueMessage,
        ) -> Result<Self::Enum, ::cosplay_codec::IntoInboundError> {
            #[allow(clippy::match_single_binding)]
            match message.opcode() {
                <Error as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlDisplayEvent::Error)
                        .map_err(::cosplay_codec::IntoInboundError::from_decode::<Error>)
                }
                <DeleteId as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlDisplayEvent::DeleteId)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<DeleteId>,
                        )
                }
                _ => Err(::cosplay_codec::IntoInboundError::UnknownOpcode(message)),
            }
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Global error values.
    ///
    /// These errors are global and can be emitted in response to any
    /// server request.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum GlobalError {
        #[allow(clippy::doc_lazy_continuation)]
        /// Server couldn't find object.
        InvalidObject,
        #[allow(clippy::doc_lazy_continuation)]
        /// Method doesn't exist on the specified interface or malformed request.
        InvalidMethod,
        #[allow(clippy::doc_lazy_continuation)]
        /// Server is out of memory.
        NoMemory,
        #[allow(clippy::doc_lazy_continuation)]
        /// Implementation error in compositor.
        Implementation,
        /// Fallback variant for undocumented entry values.
        ///
        /// Stored as an i64 to accommodate for both i32 and u32 reprs.
        Other(i64),
    }
    impl ::cosplay_codec::Enumeration<u32> for GlobalError {
        fn from_repr(repr: u32) -> Self {
            #[allow(clippy::match_single_binding)]
            match repr {
                0 => GlobalError::InvalidObject,
                1 => GlobalError::InvalidMethod,
                2 => GlobalError::NoMemory,
                3 => GlobalError::Implementation,
                other => GlobalError::Other(other as i64),
            }
        }
        fn to_repr(&self) -> u32 {
            match self {
                GlobalError::InvalidObject => 0,
                GlobalError::InvalidMethod => 1,
                GlobalError::NoMemory => 2,
                GlobalError::Implementation => 3,
                GlobalError::Other(other) => *other as u32,
            }
        }
    }
    impl ::cosplay_codec::Enumeration<i32> for GlobalError {
        fn from_repr(repr: i32) -> Self {
            #[allow(clippy::match_single_binding)]
            match repr {
                0 => GlobalError::InvalidObject,
                1 => GlobalError::InvalidMethod,
                2 => GlobalError::NoMemory,
                3 => GlobalError::Implementation,
                other => GlobalError::Other(other as i64),
            }
        }
        fn to_repr(&self) -> i32 {
            match self {
                GlobalError::InvalidObject => 0,
                GlobalError::InvalidMethod => 1,
                GlobalError::NoMemory => 2,
                GlobalError::Implementation => 3,
                GlobalError::Other(other) => *other as i32,
            }
        }
    }
}
pub mod wl_registry {
    #[allow(clippy::doc_lazy_continuation)]
    /// Global registry object.
    ///
    /// The singleton global registry object.  The server has a number of
    /// global objects that are available to all clients.  These objects
    /// typically represent an actual object in the server (for example,
    /// an input device) or they are singleton objects that provide
    /// extension functionality.
    ///
    /// When a client creates a registry object, the registry object
    /// will emit a global event for each global currently in the
    /// registry.  Globals come and go as a result of device or
    /// monitor hotplugs, reconfiguration or other events, and the
    /// registry will send out global and global_remove events to
    /// keep the client up to date with the changes.  To mark the end
    /// of the initial burst of events, the client can use the
    /// wl_display.sync request immediately after calling
    /// wl_display.get_registry.
    ///
    /// A client can bind to a global object by using the bind
    /// request.  This creates a client-side handle that lets the object
    /// emit events to the client and lets the client invoke requests on
    /// the object.
    pub struct WlRegistry;
    impl ::cosplay_codec::Interface for WlRegistry {
        const NAME: &str = "wl_registry";
        const VERSION: u32 = 1u32;
        const FROZEN: bool = false;
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Bind an object to the display.
    ///
    /// Binds a new, client-created object to the server using the
    /// specified name as the identifier.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Bind {
        #[allow(clippy::doc_lazy_continuation)]
        /// Unique numeric name of the object.
        pub name: u32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Bound object.
        pub id: ::cosplay_codec::OpaqueNewObjectId,
    }
    impl ::cosplay_codec::Message for Bind {
        type Interface = WlRegistry;
        const OP_CODE: u16 = 0u16;
        const NAME: &str = "bind";
    }
    impl ::cosplay_codec::EncodeMessage for Bind {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.name, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.id, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for Bind {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                name: ::cosplay_codec::ParseArgument::parse(_bag)?,
                id: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[derive(Debug)]
    pub enum WlRegistryRequest {
        Bind(Bind),
    }
    impl ::cosplay_codec::Inbound<::cosplay_codec::Request> for WlRegistry {
        type Enum = WlRegistryRequest;
        fn from_opaque(
            message: ::cosplay_codec::OpaqueMessage,
        ) -> Result<Self::Enum, ::cosplay_codec::IntoInboundError> {
            #[allow(clippy::match_single_binding)]
            match message.opcode() {
                <Bind as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlRegistryRequest::Bind)
                        .map_err(::cosplay_codec::IntoInboundError::from_decode::<Bind>)
                }
                _ => Err(::cosplay_codec::IntoInboundError::UnknownOpcode(message)),
            }
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Announce global object.
    ///
    /// Notify the client of global objects.
    ///
    /// The event notifies the client that a global object with
    /// the given name is now available, and it implements the
    /// given version of the given interface.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Global {
        #[allow(clippy::doc_lazy_continuation)]
        /// Numeric name of the global object.
        pub name: u32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Interface implemented by the object.
        pub interface: ::std::string::String,
        #[allow(clippy::doc_lazy_continuation)]
        /// Interface version.
        pub version: u32,
    }
    impl ::cosplay_codec::Message for Global {
        type Interface = WlRegistry;
        const OP_CODE: u16 = 0u16;
        const NAME: &str = "global";
    }
    impl ::cosplay_codec::EncodeMessage for Global {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.name, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.interface, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.version, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for Global {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                name: ::cosplay_codec::ParseArgument::parse(_bag)?,
                interface: ::cosplay_codec::ParseArgument::parse(_bag)?,
                version: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Announce removal of global object.
    ///
    /// Notify the client of removed global objects.
    ///
    /// This event notifies the client that the global identified
    /// by name is no longer available.  If the client bound to
    /// the global using the bind request, the client should now
    /// destroy that object.
    ///
    /// The object remains valid and requests to the object will be
    /// ignored until the client destroys it, to avoid races between
    /// the global going away and a client sending a request to it.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct GlobalRemove {
        #[allow(clippy::doc_lazy_continuation)]
        /// Numeric name of the global object.
        pub name: u32,
    }
    impl ::cosplay_codec::Message for GlobalRemove {
        type Interface = WlRegistry;
        const OP_CODE: u16 = 1u16;
        const NAME: &str = "global_remove";
    }
    impl ::cosplay_codec::EncodeMessage for GlobalRemove {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.name, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for GlobalRemove {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                name: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[derive(Debug)]
    pub enum WlRegistryEvent {
        Global(Global),
        GlobalRemove(GlobalRemove),
    }
    impl ::cosplay_codec::Inbound<::cosplay_codec::Event> for WlRegistry {
        type Enum = WlRegistryEvent;
        fn from_opaque(
            message: ::cosplay_codec::OpaqueMessage,
        ) -> Result<Self::Enum, ::cosplay_codec::IntoInboundError> {
            #[allow(clippy::match_single_binding)]
            match message.opcode() {
                <Global as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlRegistryEvent::Global)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<Global>,
                        )
                }
                <GlobalRemove as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlRegistryEvent::GlobalRemove)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<
                                GlobalRemove,
                            >,
                        )
                }
                _ => Err(::cosplay_codec::IntoInboundError::UnknownOpcode(message)),
            }
        }
    }
}
pub mod wl_callback {
    #[allow(clippy::doc_lazy_continuation)]
    /// Callback object.
    ///
    /// Clients can handle the 'done' event to get notified when
    /// the related request is done.
    ///
    /// Note, because wl_callback objects are created from multiple independent
    /// factory interfaces, the wl_callback interface is frozen at version 1.
    pub struct WlCallback;
    impl ::cosplay_codec::Interface for WlCallback {
        const NAME: &str = "wl_callback";
        const VERSION: u32 = 1u32;
        const FROZEN: bool = true;
    }
    #[derive(Debug)]
    pub enum WlCallbackRequest {}
    impl ::cosplay_codec::Inbound<::cosplay_codec::Request> for WlCallback {
        type Enum = WlCallbackRequest;
        fn from_opaque(
            message: ::cosplay_codec::OpaqueMessage,
        ) -> Result<Self::Enum, ::cosplay_codec::IntoInboundError> {
            #[allow(clippy::match_single_binding)]
            match message.opcode() {
                _ => Err(::cosplay_codec::IntoInboundError::UnknownOpcode(message)),
            }
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Done event.
    ///
    /// Notify the client when the related request is done.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Done {
        #[allow(clippy::doc_lazy_continuation)]
        /// Request-specific data for the callback.
        pub callback_data: u32,
    }
    impl ::cosplay_codec::Message for Done {
        type Interface = WlCallback;
        const OP_CODE: u16 = 0u16;
        const NAME: &str = "done";
    }
    impl ::cosplay_codec::EncodeMessage for Done {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.callback_data, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for Done {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                callback_data: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[derive(Debug)]
    pub enum WlCallbackEvent {
        Done(Done),
    }
    impl ::cosplay_codec::Inbound<::cosplay_codec::Event> for WlCallback {
        type Enum = WlCallbackEvent;
        fn from_opaque(
            message: ::cosplay_codec::OpaqueMessage,
        ) -> Result<Self::Enum, ::cosplay_codec::IntoInboundError> {
            #[allow(clippy::match_single_binding)]
            match message.opcode() {
                <Done as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlCallbackEvent::Done)
                        .map_err(::cosplay_codec::IntoInboundError::from_decode::<Done>)
                }
                _ => Err(::cosplay_codec::IntoInboundError::UnknownOpcode(message)),
            }
        }
    }
}
pub mod wl_compositor {
    #[allow(clippy::doc_lazy_continuation)]
    /// The compositor singleton.
    ///
    /// A compositor.  This object is a singleton global.  The
    /// compositor is in charge of combining the contents of multiple
    /// surfaces into one displayable output.
    pub struct WlCompositor;
    impl ::cosplay_codec::Interface for WlCompositor {
        const NAME: &str = "wl_compositor";
        const VERSION: u32 = 7u32;
        const FROZEN: bool = false;
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Create new surface.
    ///
    /// Ask the compositor to create a new surface.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct CreateSurface {
        #[allow(clippy::doc_lazy_continuation)]
        /// The new surface.
        pub id: ::cosplay_codec::ObjectId<crate::wl_surface::WlSurface>,
    }
    impl ::cosplay_codec::Message for CreateSurface {
        type Interface = WlCompositor;
        const OP_CODE: u16 = 0u16;
        const NAME: &str = "create_surface";
    }
    impl ::cosplay_codec::EncodeMessage for CreateSurface {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.id, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for CreateSurface {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                id: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Create new region.
    ///
    /// Ask the compositor to create a new region.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct CreateRegion {
        #[allow(clippy::doc_lazy_continuation)]
        /// The new region.
        pub id: ::cosplay_codec::ObjectId<crate::wl_region::WlRegion>,
    }
    impl ::cosplay_codec::Message for CreateRegion {
        type Interface = WlCompositor;
        const OP_CODE: u16 = 1u16;
        const NAME: &str = "create_region";
    }
    impl ::cosplay_codec::EncodeMessage for CreateRegion {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.id, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for CreateRegion {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                id: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Destroy wl_compositor.
    ///
    /// This request destroys the wl_compositor. This has no effect on any other objects.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Release;
    impl ::cosplay_codec::Message for Release {
        type Interface = WlCompositor;
        const OP_CODE: u16 = 2u16;
        const NAME: &str = "release";
    }
    impl ::cosplay_codec::EncodeMessage for Release {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {}
    }
    impl ::cosplay_codec::DecodeMessage for Release {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self)
        }
    }
    impl ::cosplay_codec::ReleaseRequest for WlCompositor {
        type Message = Release;
        fn message() -> Self::Message {
            Release
        }
    }
    #[derive(Debug)]
    pub enum WlCompositorRequest {
        CreateSurface(CreateSurface),
        CreateRegion(CreateRegion),
        Release(Release),
    }
    impl ::cosplay_codec::Inbound<::cosplay_codec::Request> for WlCompositor {
        type Enum = WlCompositorRequest;
        fn from_opaque(
            message: ::cosplay_codec::OpaqueMessage,
        ) -> Result<Self::Enum, ::cosplay_codec::IntoInboundError> {
            #[allow(clippy::match_single_binding)]
            match message.opcode() {
                <CreateSurface as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlCompositorRequest::CreateSurface)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<
                                CreateSurface,
                            >,
                        )
                }
                <CreateRegion as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlCompositorRequest::CreateRegion)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<
                                CreateRegion,
                            >,
                        )
                }
                <Release as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlCompositorRequest::Release)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<Release>,
                        )
                }
                _ => Err(::cosplay_codec::IntoInboundError::UnknownOpcode(message)),
            }
        }
    }
    #[derive(Debug)]
    pub enum WlCompositorEvent {}
    impl ::cosplay_codec::Inbound<::cosplay_codec::Event> for WlCompositor {
        type Enum = WlCompositorEvent;
        fn from_opaque(
            message: ::cosplay_codec::OpaqueMessage,
        ) -> Result<Self::Enum, ::cosplay_codec::IntoInboundError> {
            #[allow(clippy::match_single_binding)]
            match message.opcode() {
                _ => Err(::cosplay_codec::IntoInboundError::UnknownOpcode(message)),
            }
        }
    }
}
pub mod wl_shm_pool {
    #[allow(clippy::doc_lazy_continuation)]
    /// A shared memory pool.
    ///
    /// The wl_shm_pool object encapsulates a piece of memory shared
    /// between the compositor and client.  Through the wl_shm_pool
    /// object, the client can allocate shared memory wl_buffer objects.
    /// All objects created through the same pool share the same
    /// underlying mapped memory. Reusing the mapped memory avoids the
    /// setup/teardown overhead and is useful when interactively resizing
    /// a surface or for many small buffers.
    pub struct WlShmPool;
    impl ::cosplay_codec::Interface for WlShmPool {
        const NAME: &str = "wl_shm_pool";
        const VERSION: u32 = 3u32;
        const FROZEN: bool = false;
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Create a buffer from the pool.
    ///
    /// Create a wl_buffer object from the pool.
    ///
    /// The buffer is created offset bytes into the pool and has
    /// width and height as specified.  The stride argument specifies
    /// the number of bytes from the beginning of one row to the beginning
    /// of the next.  The format is the pixel format of the buffer and
    /// must be one of those advertised through the wl_shm.format event.
    ///
    /// A buffer will keep a reference to the pool it was created from
    /// so it is valid to destroy the pool immediately after creating
    /// a buffer from it.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct CreateBuffer {
        #[allow(clippy::doc_lazy_continuation)]
        /// Buffer to create.
        pub id: ::cosplay_codec::ObjectId<crate::wl_buffer::WlBuffer>,
        #[allow(clippy::doc_lazy_continuation)]
        /// Buffer byte offset within the pool.
        pub offset: i32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Buffer width, in pixels.
        pub width: i32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Buffer height, in pixels.
        pub height: i32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Number of bytes from the beginning of one row to the beginning of the next row.
        pub stride: i32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Buffer pixel format.
        pub format: ::cosplay_codec::EnumArg<crate::wl_shm::PixelFormat, u32>,
    }
    impl ::cosplay_codec::Message for CreateBuffer {
        type Interface = WlShmPool;
        const OP_CODE: u16 = 0u16;
        const NAME: &str = "create_buffer";
    }
    impl ::cosplay_codec::EncodeMessage for CreateBuffer {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.id, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.offset, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.width, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.height, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.stride, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.format, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for CreateBuffer {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                id: ::cosplay_codec::ParseArgument::parse(_bag)?,
                offset: ::cosplay_codec::ParseArgument::parse(_bag)?,
                width: ::cosplay_codec::ParseArgument::parse(_bag)?,
                height: ::cosplay_codec::ParseArgument::parse(_bag)?,
                stride: ::cosplay_codec::ParseArgument::parse(_bag)?,
                format: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Destroy the pool.
    ///
    /// Destroy the shared memory pool.
    ///
    /// The mmapped memory will be released when all
    /// buffers that have been created from this pool
    /// are gone.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Destroy;
    impl ::cosplay_codec::Message for Destroy {
        type Interface = WlShmPool;
        const OP_CODE: u16 = 1u16;
        const NAME: &str = "destroy";
    }
    impl ::cosplay_codec::EncodeMessage for Destroy {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {}
    }
    impl ::cosplay_codec::DecodeMessage for Destroy {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self)
        }
    }
    impl ::cosplay_codec::ReleaseRequest for WlShmPool {
        type Message = Destroy;
        fn message() -> Self::Message {
            Destroy
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Change the size of the pool mapping.
    ///
    /// This request will cause the server to remap the backing memory
    /// for the pool from the file descriptor passed when the pool was
    /// created, but using the new size.  This request can only be
    /// used to make the pool bigger.
    ///
    /// This request only changes the amount of bytes that are mmapped
    /// by the server and does not touch the file corresponding to the
    /// file descriptor passed at creation time. It is the client's
    /// responsibility to ensure that the file is at least as big as
    /// the new pool size.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Resize {
        #[allow(clippy::doc_lazy_continuation)]
        /// New size of the pool, in bytes.
        pub size: i32,
    }
    impl ::cosplay_codec::Message for Resize {
        type Interface = WlShmPool;
        const OP_CODE: u16 = 2u16;
        const NAME: &str = "resize";
    }
    impl ::cosplay_codec::EncodeMessage for Resize {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.size, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for Resize {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                size: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[derive(Debug)]
    pub enum WlShmPoolRequest {
        CreateBuffer(CreateBuffer),
        Destroy(Destroy),
        Resize(Resize),
    }
    impl ::cosplay_codec::Inbound<::cosplay_codec::Request> for WlShmPool {
        type Enum = WlShmPoolRequest;
        fn from_opaque(
            message: ::cosplay_codec::OpaqueMessage,
        ) -> Result<Self::Enum, ::cosplay_codec::IntoInboundError> {
            #[allow(clippy::match_single_binding)]
            match message.opcode() {
                <CreateBuffer as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlShmPoolRequest::CreateBuffer)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<
                                CreateBuffer,
                            >,
                        )
                }
                <Destroy as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlShmPoolRequest::Destroy)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<Destroy>,
                        )
                }
                <Resize as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlShmPoolRequest::Resize)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<Resize>,
                        )
                }
                _ => Err(::cosplay_codec::IntoInboundError::UnknownOpcode(message)),
            }
        }
    }
    #[derive(Debug)]
    pub enum WlShmPoolEvent {}
    impl ::cosplay_codec::Inbound<::cosplay_codec::Event> for WlShmPool {
        type Enum = WlShmPoolEvent;
        fn from_opaque(
            message: ::cosplay_codec::OpaqueMessage,
        ) -> Result<Self::Enum, ::cosplay_codec::IntoInboundError> {
            #[allow(clippy::match_single_binding)]
            match message.opcode() {
                _ => Err(::cosplay_codec::IntoInboundError::UnknownOpcode(message)),
            }
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Wl_shm_pool error values.
    ///
    /// These errors can be emitted in response to wl_shm_pool requests.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum Error {
        #[allow(clippy::doc_lazy_continuation)]
        /// Buffer format is not known.
        InvalidFormat,
        #[allow(clippy::doc_lazy_continuation)]
        /// Invalid size or stride during buffer creation.
        InvalidStride,
        /// Fallback variant for undocumented entry values.
        ///
        /// Stored as an i64 to accommodate for both i32 and u32 reprs.
        Other(i64),
    }
    impl ::cosplay_codec::Enumeration<u32> for Error {
        fn from_repr(repr: u32) -> Self {
            #[allow(clippy::match_single_binding)]
            match repr {
                0 => Error::InvalidFormat,
                1 => Error::InvalidStride,
                other => Error::Other(other as i64),
            }
        }
        fn to_repr(&self) -> u32 {
            match self {
                Error::InvalidFormat => 0,
                Error::InvalidStride => 1,
                Error::Other(other) => *other as u32,
            }
        }
    }
    impl ::cosplay_codec::Enumeration<i32> for Error {
        fn from_repr(repr: i32) -> Self {
            #[allow(clippy::match_single_binding)]
            match repr {
                0 => Error::InvalidFormat,
                1 => Error::InvalidStride,
                other => Error::Other(other as i64),
            }
        }
        fn to_repr(&self) -> i32 {
            match self {
                Error::InvalidFormat => 0,
                Error::InvalidStride => 1,
                Error::Other(other) => *other as i32,
            }
        }
    }
}
pub mod wl_shm {
    #[allow(clippy::doc_lazy_continuation)]
    /// Shared memory support.
    ///
    /// A singleton global object that provides support for shared
    /// memory.
    ///
    /// Clients can create wl_shm_pool objects using the create_pool
    /// request.
    ///
    /// On binding the wl_shm object one or more format events
    /// are emitted to inform clients about the valid pixel formats
    /// that can be used for buffers.
    pub struct WlShm;
    impl ::cosplay_codec::Interface for WlShm {
        const NAME: &str = "wl_shm";
        const VERSION: u32 = 3u32;
        const FROZEN: bool = false;
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Create a shm pool.
    ///
    /// Create a new wl_shm_pool object.
    ///
    /// The pool can be used to create shared memory based buffer
    /// objects.  The server will mmap size bytes of the passed file
    /// descriptor, to use as backing memory for the pool.
    #[derive(Debug)]
    pub struct CreatePool {
        #[allow(clippy::doc_lazy_continuation)]
        /// Pool to create.
        pub id: ::cosplay_codec::ObjectId<crate::wl_shm_pool::WlShmPool>,
        #[allow(clippy::doc_lazy_continuation)]
        /// File descriptor for the pool.
        pub fd: ::std::sync::Arc<::std::os::fd::OwnedFd>,
        #[allow(clippy::doc_lazy_continuation)]
        /// Pool size, in bytes.
        pub size: i32,
    }
    impl ::cosplay_codec::Message for CreatePool {
        type Interface = WlShm;
        const OP_CODE: u16 = 0u16;
        const NAME: &str = "create_pool";
    }
    impl ::cosplay_codec::EncodeMessage for CreatePool {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.id, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.fd, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.size, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for CreatePool {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                id: ::cosplay_codec::ParseArgument::parse(_bag)?,
                fd: ::cosplay_codec::ParseArgument::parse(_bag)?,
                size: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Release the shm object.
    ///
    /// Using this request a client can tell the server that it is not going to
    /// use the shm object anymore.
    ///
    /// Objects created via this interface remain unaffected.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Release;
    impl ::cosplay_codec::Message for Release {
        type Interface = WlShm;
        const OP_CODE: u16 = 1u16;
        const NAME: &str = "release";
    }
    impl ::cosplay_codec::EncodeMessage for Release {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {}
    }
    impl ::cosplay_codec::DecodeMessage for Release {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self)
        }
    }
    impl ::cosplay_codec::ReleaseRequest for WlShm {
        type Message = Release;
        fn message() -> Self::Message {
            Release
        }
    }
    #[derive(Debug)]
    pub enum WlShmRequest {
        CreatePool(CreatePool),
        Release(Release),
    }
    impl ::cosplay_codec::Inbound<::cosplay_codec::Request> for WlShm {
        type Enum = WlShmRequest;
        fn from_opaque(
            message: ::cosplay_codec::OpaqueMessage,
        ) -> Result<Self::Enum, ::cosplay_codec::IntoInboundError> {
            #[allow(clippy::match_single_binding)]
            match message.opcode() {
                <CreatePool as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlShmRequest::CreatePool)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<CreatePool>,
                        )
                }
                <Release as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlShmRequest::Release)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<Release>,
                        )
                }
                _ => Err(::cosplay_codec::IntoInboundError::UnknownOpcode(message)),
            }
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Pixel format description.
    ///
    /// Informs the client about a valid pixel format that
    /// can be used for buffers. Known formats include
    /// argb8888 and xrgb8888.
    ///
    /// Extensions to drm_fourcc.h (or the format enum) do not require
    /// increasing the wl_shm version; as a result, clients may receive format
    /// codes which were not in the list at the time the client was made.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Format {
        #[allow(clippy::doc_lazy_continuation)]
        /// Buffer pixel format.
        pub format: ::cosplay_codec::EnumArg<PixelFormat, u32>,
    }
    impl ::cosplay_codec::Message for Format {
        type Interface = WlShm;
        const OP_CODE: u16 = 0u16;
        const NAME: &str = "format";
    }
    impl ::cosplay_codec::EncodeMessage for Format {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.format, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for Format {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                format: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[derive(Debug)]
    pub enum WlShmEvent {
        Format(Format),
    }
    impl ::cosplay_codec::Inbound<::cosplay_codec::Event> for WlShm {
        type Enum = WlShmEvent;
        fn from_opaque(
            message: ::cosplay_codec::OpaqueMessage,
        ) -> Result<Self::Enum, ::cosplay_codec::IntoInboundError> {
            #[allow(clippy::match_single_binding)]
            match message.opcode() {
                <Format as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlShmEvent::Format)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<Format>,
                        )
                }
                _ => Err(::cosplay_codec::IntoInboundError::UnknownOpcode(message)),
            }
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Wl_shm error values.
    ///
    /// These errors can be emitted in response to wl_shm requests.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum Error {
        #[allow(clippy::doc_lazy_continuation)]
        /// Buffer format is not known.
        InvalidFormat,
        #[allow(clippy::doc_lazy_continuation)]
        /// Invalid size or stride during pool creation.
        InvalidStride,
        #[allow(clippy::doc_lazy_continuation)]
        /// Mmapping the file descriptor failed.
        InvalidFd,
        /// Fallback variant for undocumented entry values.
        ///
        /// Stored as an i64 to accommodate for both i32 and u32 reprs.
        Other(i64),
    }
    impl ::cosplay_codec::Enumeration<u32> for Error {
        fn from_repr(repr: u32) -> Self {
            #[allow(clippy::match_single_binding)]
            match repr {
                0 => Error::InvalidFormat,
                1 => Error::InvalidStride,
                2 => Error::InvalidFd,
                other => Error::Other(other as i64),
            }
        }
        fn to_repr(&self) -> u32 {
            match self {
                Error::InvalidFormat => 0,
                Error::InvalidStride => 1,
                Error::InvalidFd => 2,
                Error::Other(other) => *other as u32,
            }
        }
    }
    impl ::cosplay_codec::Enumeration<i32> for Error {
        fn from_repr(repr: i32) -> Self {
            #[allow(clippy::match_single_binding)]
            match repr {
                0 => Error::InvalidFormat,
                1 => Error::InvalidStride,
                2 => Error::InvalidFd,
                other => Error::Other(other as i64),
            }
        }
        fn to_repr(&self) -> i32 {
            match self {
                Error::InvalidFormat => 0,
                Error::InvalidStride => 1,
                Error::InvalidFd => 2,
                Error::Other(other) => *other as i32,
            }
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Pixel formats.
    ///
    /// This describes the memory layout of an individual pixel.
    ///
    /// All renderers should support argb8888 and xrgb8888 but any other
    /// formats are optional and may not be supported by the particular
    /// renderer in use.
    ///
    /// The drm format codes match the macros defined in drm_fourcc.h, except
    /// argb8888 and xrgb8888. The formats actually supported by the compositor
    /// will be reported by the format event. See drm_fourcc.h for more detailed
    /// format descriptions.
    ///
    /// For all wl_shm formats and unless specified in another protocol
    /// extension, pre-multiplied alpha is used for pixel values.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum PixelFormat {
        #[allow(clippy::doc_lazy_continuation)]
        /// 32-bit ARGB format, [31:0] A:R:G:B 8:8:8:8 little endian.
        Argb8888,
        #[allow(clippy::doc_lazy_continuation)]
        /// 32-bit RGB format, [31:0] x:R:G:B 8:8:8:8 little endian.
        Xrgb8888,
        #[allow(clippy::doc_lazy_continuation)]
        /// 8-bit color index format, [7:0] C.
        C8,
        #[allow(clippy::doc_lazy_continuation)]
        /// 8-bit RGB format, [7:0] R:G:B 3:3:2.
        Rgb332,
        #[allow(clippy::doc_lazy_continuation)]
        /// 8-bit BGR format, [7:0] B:G:R 2:3:3.
        Bgr233,
        #[allow(clippy::doc_lazy_continuation)]
        /// 16-bit xRGB format, [15:0] x:R:G:B 4:4:4:4 little endian.
        Xrgb4444,
        #[allow(clippy::doc_lazy_continuation)]
        /// 16-bit xBGR format, [15:0] x:B:G:R 4:4:4:4 little endian.
        Xbgr4444,
        #[allow(clippy::doc_lazy_continuation)]
        /// 16-bit RGBx format, [15:0] R:G:B:x 4:4:4:4 little endian.
        Rgbx4444,
        #[allow(clippy::doc_lazy_continuation)]
        /// 16-bit BGRx format, [15:0] B:G:R:x 4:4:4:4 little endian.
        Bgrx4444,
        #[allow(clippy::doc_lazy_continuation)]
        /// 16-bit ARGB format, [15:0] A:R:G:B 4:4:4:4 little endian.
        Argb4444,
        #[allow(clippy::doc_lazy_continuation)]
        /// 16-bit ABGR format, [15:0] A:B:G:R 4:4:4:4 little endian.
        Abgr4444,
        #[allow(clippy::doc_lazy_continuation)]
        /// 16-bit RGBA format, [15:0] R:G:B:A 4:4:4:4 little endian.
        Rgba4444,
        #[allow(clippy::doc_lazy_continuation)]
        /// 16-bit BGRA format, [15:0] B:G:R:A 4:4:4:4 little endian.
        Bgra4444,
        #[allow(clippy::doc_lazy_continuation)]
        /// 16-bit xRGB format, [15:0] x:R:G:B 1:5:5:5 little endian.
        Xrgb1555,
        #[allow(clippy::doc_lazy_continuation)]
        /// 16-bit xBGR 1555 format, [15:0] x:B:G:R 1:5:5:5 little endian.
        Xbgr1555,
        #[allow(clippy::doc_lazy_continuation)]
        /// 16-bit RGBx 5551 format, [15:0] R:G:B:x 5:5:5:1 little endian.
        Rgbx5551,
        #[allow(clippy::doc_lazy_continuation)]
        /// 16-bit BGRx 5551 format, [15:0] B:G:R:x 5:5:5:1 little endian.
        Bgrx5551,
        #[allow(clippy::doc_lazy_continuation)]
        /// 16-bit ARGB 1555 format, [15:0] A:R:G:B 1:5:5:5 little endian.
        Argb1555,
        #[allow(clippy::doc_lazy_continuation)]
        /// 16-bit ABGR 1555 format, [15:0] A:B:G:R 1:5:5:5 little endian.
        Abgr1555,
        #[allow(clippy::doc_lazy_continuation)]
        /// 16-bit RGBA 5551 format, [15:0] R:G:B:A 5:5:5:1 little endian.
        Rgba5551,
        #[allow(clippy::doc_lazy_continuation)]
        /// 16-bit BGRA 5551 format, [15:0] B:G:R:A 5:5:5:1 little endian.
        Bgra5551,
        #[allow(clippy::doc_lazy_continuation)]
        /// 16-bit RGB 565 format, [15:0] R:G:B 5:6:5 little endian.
        Rgb565,
        #[allow(clippy::doc_lazy_continuation)]
        /// 16-bit BGR 565 format, [15:0] B:G:R 5:6:5 little endian.
        Bgr565,
        #[allow(clippy::doc_lazy_continuation)]
        /// 24-bit RGB format, [23:0] R:G:B little endian.
        Rgb888,
        #[allow(clippy::doc_lazy_continuation)]
        /// 24-bit BGR format, [23:0] B:G:R little endian.
        Bgr888,
        #[allow(clippy::doc_lazy_continuation)]
        /// 32-bit xBGR format, [31:0] x:B:G:R 8:8:8:8 little endian.
        Xbgr8888,
        #[allow(clippy::doc_lazy_continuation)]
        /// 32-bit RGBx format, [31:0] R:G:B:x 8:8:8:8 little endian.
        Rgbx8888,
        #[allow(clippy::doc_lazy_continuation)]
        /// 32-bit BGRx format, [31:0] B:G:R:x 8:8:8:8 little endian.
        Bgrx8888,
        #[allow(clippy::doc_lazy_continuation)]
        /// 32-bit ABGR format, [31:0] A:B:G:R 8:8:8:8 little endian.
        Abgr8888,
        #[allow(clippy::doc_lazy_continuation)]
        /// 32-bit RGBA format, [31:0] R:G:B:A 8:8:8:8 little endian.
        Rgba8888,
        #[allow(clippy::doc_lazy_continuation)]
        /// 32-bit BGRA format, [31:0] B:G:R:A 8:8:8:8 little endian.
        Bgra8888,
        #[allow(clippy::doc_lazy_continuation)]
        /// 32-bit xRGB format, [31:0] x:R:G:B 2:10:10:10 little endian.
        Xrgb2101010,
        #[allow(clippy::doc_lazy_continuation)]
        /// 32-bit xBGR format, [31:0] x:B:G:R 2:10:10:10 little endian.
        Xbgr2101010,
        #[allow(clippy::doc_lazy_continuation)]
        /// 32-bit RGBx format, [31:0] R:G:B:x 10:10:10:2 little endian.
        Rgbx1010102,
        #[allow(clippy::doc_lazy_continuation)]
        /// 32-bit BGRx format, [31:0] B:G:R:x 10:10:10:2 little endian.
        Bgrx1010102,
        #[allow(clippy::doc_lazy_continuation)]
        /// 32-bit ARGB format, [31:0] A:R:G:B 2:10:10:10 little endian.
        Argb2101010,
        #[allow(clippy::doc_lazy_continuation)]
        /// 32-bit ABGR format, [31:0] A:B:G:R 2:10:10:10 little endian.
        Abgr2101010,
        #[allow(clippy::doc_lazy_continuation)]
        /// 32-bit RGBA format, [31:0] R:G:B:A 10:10:10:2 little endian.
        Rgba1010102,
        #[allow(clippy::doc_lazy_continuation)]
        /// 32-bit BGRA format, [31:0] B:G:R:A 10:10:10:2 little endian.
        Bgra1010102,
        #[allow(clippy::doc_lazy_continuation)]
        /// Packed YCbCr format, [31:0] Cr0:Y1:Cb0:Y0 8:8:8:8 little endian.
        Yuyv,
        #[allow(clippy::doc_lazy_continuation)]
        /// Packed YCbCr format, [31:0] Cb0:Y1:Cr0:Y0 8:8:8:8 little endian.
        Yvyu,
        #[allow(clippy::doc_lazy_continuation)]
        /// Packed YCbCr format, [31:0] Y1:Cr0:Y0:Cb0 8:8:8:8 little endian.
        Uyvy,
        #[allow(clippy::doc_lazy_continuation)]
        /// Packed YCbCr format, [31:0] Y1:Cb0:Y0:Cr0 8:8:8:8 little endian.
        Vyuy,
        #[allow(clippy::doc_lazy_continuation)]
        /// Packed AYCbCr format, [31:0] A:Y:Cb:Cr 8:8:8:8 little endian.
        Ayuv,
        #[allow(clippy::doc_lazy_continuation)]
        /// 2 plane YCbCr Cr:Cb format, 2x2 subsampled Cr:Cb plane.
        Nv12,
        #[allow(clippy::doc_lazy_continuation)]
        /// 2 plane YCbCr Cb:Cr format, 2x2 subsampled Cb:Cr plane.
        Nv21,
        #[allow(clippy::doc_lazy_continuation)]
        /// 2 plane YCbCr Cr:Cb format, 2x1 subsampled Cr:Cb plane.
        Nv16,
        #[allow(clippy::doc_lazy_continuation)]
        /// 2 plane YCbCr Cb:Cr format, 2x1 subsampled Cb:Cr plane.
        Nv61,
        #[allow(clippy::doc_lazy_continuation)]
        /// 3 plane YCbCr format, 4x4 subsampled Cb (1) and Cr (2) planes.
        Yuv410,
        #[allow(clippy::doc_lazy_continuation)]
        /// 3 plane YCbCr format, 4x4 subsampled Cr (1) and Cb (2) planes.
        Yvu410,
        #[allow(clippy::doc_lazy_continuation)]
        /// 3 plane YCbCr format, 4x1 subsampled Cb (1) and Cr (2) planes.
        Yuv411,
        #[allow(clippy::doc_lazy_continuation)]
        /// 3 plane YCbCr format, 4x1 subsampled Cr (1) and Cb (2) planes.
        Yvu411,
        #[allow(clippy::doc_lazy_continuation)]
        /// 3 plane YCbCr format, 2x2 subsampled Cb (1) and Cr (2) planes.
        Yuv420,
        #[allow(clippy::doc_lazy_continuation)]
        /// 3 plane YCbCr format, 2x2 subsampled Cr (1) and Cb (2) planes.
        Yvu420,
        #[allow(clippy::doc_lazy_continuation)]
        /// 3 plane YCbCr format, 2x1 subsampled Cb (1) and Cr (2) planes.
        Yuv422,
        #[allow(clippy::doc_lazy_continuation)]
        /// 3 plane YCbCr format, 2x1 subsampled Cr (1) and Cb (2) planes.
        Yvu422,
        #[allow(clippy::doc_lazy_continuation)]
        /// 3 plane YCbCr format, non-subsampled Cb (1) and Cr (2) planes.
        Yuv444,
        #[allow(clippy::doc_lazy_continuation)]
        /// 3 plane YCbCr format, non-subsampled Cr (1) and Cb (2) planes.
        Yvu444,
        #[allow(clippy::doc_lazy_continuation)]
        /// [7:0] R.
        R8,
        #[allow(clippy::doc_lazy_continuation)]
        /// [15:0] R little endian.
        R16,
        #[allow(clippy::doc_lazy_continuation)]
        /// [15:0] R:G 8:8 little endian.
        Rg88,
        #[allow(clippy::doc_lazy_continuation)]
        /// [15:0] G:R 8:8 little endian.
        Gr88,
        #[allow(clippy::doc_lazy_continuation)]
        /// [31:0] R:G 16:16 little endian.
        Rg1616,
        #[allow(clippy::doc_lazy_continuation)]
        /// [31:0] G:R 16:16 little endian.
        Gr1616,
        #[allow(clippy::doc_lazy_continuation)]
        /// [63:0] x:R:G:B 16:16:16:16 little endian.
        Xrgb16161616f,
        #[allow(clippy::doc_lazy_continuation)]
        /// [63:0] x:B:G:R 16:16:16:16 little endian.
        Xbgr16161616f,
        #[allow(clippy::doc_lazy_continuation)]
        /// [63:0] A:R:G:B 16:16:16:16 little endian.
        Argb16161616f,
        #[allow(clippy::doc_lazy_continuation)]
        /// [63:0] A:B:G:R 16:16:16:16 little endian.
        Abgr16161616f,
        #[allow(clippy::doc_lazy_continuation)]
        /// [31:0] X:Y:Cb:Cr 8:8:8:8 little endian.
        Xyuv8888,
        #[allow(clippy::doc_lazy_continuation)]
        /// [23:0] Cr:Cb:Y 8:8:8 little endian.
        Vuy888,
        #[allow(clippy::doc_lazy_continuation)]
        /// Y followed by U then V, 10:10:10. Non-linear modifier only.
        Vuy101010,
        #[allow(clippy::doc_lazy_continuation)]
        /// [63:0] Cr0:0:Y1:0:Cb0:0:Y0:0 10:6:10:6:10:6:10:6 little endian per 2 Y pixels.
        Y210,
        #[allow(clippy::doc_lazy_continuation)]
        /// [63:0] Cr0:0:Y1:0:Cb0:0:Y0:0 12:4:12:4:12:4:12:4 little endian per 2 Y pixels.
        Y212,
        #[allow(clippy::doc_lazy_continuation)]
        /// [63:0] Cr0:Y1:Cb0:Y0 16:16:16:16 little endian per 2 Y pixels.
        Y216,
        #[allow(clippy::doc_lazy_continuation)]
        /// [31:0] A:Cr:Y:Cb 2:10:10:10 little endian.
        Y410,
        #[allow(clippy::doc_lazy_continuation)]
        /// [63:0] A:0:Cr:0:Y:0:Cb:0 12:4:12:4:12:4:12:4 little endian.
        Y412,
        #[allow(clippy::doc_lazy_continuation)]
        /// [63:0] A:Cr:Y:Cb 16:16:16:16 little endian.
        Y416,
        #[allow(clippy::doc_lazy_continuation)]
        /// [31:0] X:Cr:Y:Cb 2:10:10:10 little endian.
        Xvyu2101010,
        #[allow(clippy::doc_lazy_continuation)]
        /// [63:0] X:0:Cr:0:Y:0:Cb:0 12:4:12:4:12:4:12:4 little endian.
        Xvyu1216161616,
        #[allow(clippy::doc_lazy_continuation)]
        /// [63:0] X:Cr:Y:Cb 16:16:16:16 little endian.
        Xvyu16161616,
        #[allow(clippy::doc_lazy_continuation)]
        /// [63:0]   A3:A2:Y3:0:Cr0:0:Y2:0:A1:A0:Y1:0:Cb0:0:Y0:0  1:1:8:2:8:2:8:2:1:1:8:2:8:2:8:2 little endian.
        Y0l0,
        #[allow(clippy::doc_lazy_continuation)]
        /// [63:0]   X3:X2:Y3:0:Cr0:0:Y2:0:X1:X0:Y1:0:Cb0:0:Y0:0  1:1:8:2:8:2:8:2:1:1:8:2:8:2:8:2 little endian.
        X0l0,
        #[allow(clippy::doc_lazy_continuation)]
        /// [63:0]   A3:A2:Y3:Cr0:Y2:A1:A0:Y1:Cb0:Y0  1:1:10:10:10:1:1:10:10:10 little endian.
        Y0l2,
        #[allow(clippy::doc_lazy_continuation)]
        /// [63:0]   X3:X2:Y3:Cr0:Y2:X1:X0:Y1:Cb0:Y0  1:1:10:10:10:1:1:10:10:10 little endian.
        X0l2,
        #[allow(clippy::doc_lazy_continuation)]
        Yuv4208bit,
        #[allow(clippy::doc_lazy_continuation)]
        Yuv42010bit,
        #[allow(clippy::doc_lazy_continuation)]
        Xrgb8888A8,
        #[allow(clippy::doc_lazy_continuation)]
        Xbgr8888A8,
        #[allow(clippy::doc_lazy_continuation)]
        Rgbx8888A8,
        #[allow(clippy::doc_lazy_continuation)]
        Bgrx8888A8,
        #[allow(clippy::doc_lazy_continuation)]
        Rgb888A8,
        #[allow(clippy::doc_lazy_continuation)]
        Bgr888A8,
        #[allow(clippy::doc_lazy_continuation)]
        Rgb565A8,
        #[allow(clippy::doc_lazy_continuation)]
        Bgr565A8,
        #[allow(clippy::doc_lazy_continuation)]
        /// Non-subsampled Cr:Cb plane.
        Nv24,
        #[allow(clippy::doc_lazy_continuation)]
        /// Non-subsampled Cb:Cr plane.
        Nv42,
        #[allow(clippy::doc_lazy_continuation)]
        /// 2x1 subsampled Cr:Cb plane, 10 bit per channel.
        P210,
        #[allow(clippy::doc_lazy_continuation)]
        /// 2x2 subsampled Cr:Cb plane 10 bits per channel.
        P010,
        #[allow(clippy::doc_lazy_continuation)]
        /// 2x2 subsampled Cr:Cb plane 12 bits per channel.
        P012,
        #[allow(clippy::doc_lazy_continuation)]
        /// 2x2 subsampled Cr:Cb plane 16 bits per channel.
        P016,
        #[allow(clippy::doc_lazy_continuation)]
        /// [63:0] A:x:B:x:G:x:R:x 10:6:10:6:10:6:10:6 little endian.
        Axbxgxrx106106106106,
        #[allow(clippy::doc_lazy_continuation)]
        /// 2x2 subsampled Cr:Cb plane.
        Nv15,
        #[allow(clippy::doc_lazy_continuation)]
        Q410,
        #[allow(clippy::doc_lazy_continuation)]
        Q401,
        #[allow(clippy::doc_lazy_continuation)]
        /// [63:0] x:R:G:B 16:16:16:16 little endian.
        Xrgb16161616,
        #[allow(clippy::doc_lazy_continuation)]
        /// [63:0] x:B:G:R 16:16:16:16 little endian.
        Xbgr16161616,
        #[allow(clippy::doc_lazy_continuation)]
        /// [63:0] A:R:G:B 16:16:16:16 little endian.
        Argb16161616,
        #[allow(clippy::doc_lazy_continuation)]
        /// [63:0] A:B:G:R 16:16:16:16 little endian.
        Abgr16161616,
        #[allow(clippy::doc_lazy_continuation)]
        /// [7:0] C0:C1:C2:C3:C4:C5:C6:C7 1:1:1:1:1:1:1:1 eight pixels/byte.
        C1,
        #[allow(clippy::doc_lazy_continuation)]
        /// [7:0] C0:C1:C2:C3 2:2:2:2 four pixels/byte.
        C2,
        #[allow(clippy::doc_lazy_continuation)]
        /// [7:0] C0:C1 4:4 two pixels/byte.
        C4,
        #[allow(clippy::doc_lazy_continuation)]
        /// [7:0] D0:D1:D2:D3:D4:D5:D6:D7 1:1:1:1:1:1:1:1 eight pixels/byte.
        D1,
        #[allow(clippy::doc_lazy_continuation)]
        /// [7:0] D0:D1:D2:D3 2:2:2:2 four pixels/byte.
        D2,
        #[allow(clippy::doc_lazy_continuation)]
        /// [7:0] D0:D1 4:4 two pixels/byte.
        D4,
        #[allow(clippy::doc_lazy_continuation)]
        /// [7:0] D.
        D8,
        #[allow(clippy::doc_lazy_continuation)]
        /// [7:0] R0:R1:R2:R3:R4:R5:R6:R7 1:1:1:1:1:1:1:1 eight pixels/byte.
        R1,
        #[allow(clippy::doc_lazy_continuation)]
        /// [7:0] R0:R1:R2:R3 2:2:2:2 four pixels/byte.
        R2,
        #[allow(clippy::doc_lazy_continuation)]
        /// [7:0] R0:R1 4:4 two pixels/byte.
        R4,
        #[allow(clippy::doc_lazy_continuation)]
        /// [15:0] x:R 6:10 little endian.
        R10,
        #[allow(clippy::doc_lazy_continuation)]
        /// [15:0] x:R 4:12 little endian.
        R12,
        #[allow(clippy::doc_lazy_continuation)]
        /// [31:0] A:Cr:Cb:Y 8:8:8:8 little endian.
        Avuy8888,
        #[allow(clippy::doc_lazy_continuation)]
        /// [31:0] X:Cr:Cb:Y 8:8:8:8 little endian.
        Xvuy8888,
        #[allow(clippy::doc_lazy_continuation)]
        /// 2x2 subsampled Cr:Cb plane 10 bits per channel packed.
        P030,
        #[allow(clippy::doc_lazy_continuation)]
        /// [47:0] R:G:B 16:16:16 little endian.
        Rgb161616,
        #[allow(clippy::doc_lazy_continuation)]
        /// [47:0] B:G:R 16:16:16 little endian.
        Bgr161616,
        #[allow(clippy::doc_lazy_continuation)]
        /// [15:0] R 16 little endian.
        R16f,
        #[allow(clippy::doc_lazy_continuation)]
        /// [31:0] G:R 16:16 little endian.
        Gr1616f,
        #[allow(clippy::doc_lazy_continuation)]
        /// [47:0] B:G:R 16:16:16 little endian.
        Bgr161616f,
        #[allow(clippy::doc_lazy_continuation)]
        /// [31:0] R 32 little endian.
        R32f,
        #[allow(clippy::doc_lazy_continuation)]
        /// [63:0] G:R 32:32 little endian.
        Gr3232f,
        #[allow(clippy::doc_lazy_continuation)]
        /// [95:0] B:G:R 32:32:32 little endian.
        Bgr323232f,
        #[allow(clippy::doc_lazy_continuation)]
        /// [127:0] A:B:G:R 32:32:32:32 little endian.
        Abgr32323232f,
        #[allow(clippy::doc_lazy_continuation)]
        /// 2x1 subsampled Cr:Cb plane.
        Nv20,
        #[allow(clippy::doc_lazy_continuation)]
        /// Non-subsampled Cr:Cb plane.
        Nv30,
        #[allow(clippy::doc_lazy_continuation)]
        /// 2x2 subsampled Cb (1) and Cr (2) planes 10 bits per channel.
        S010,
        #[allow(clippy::doc_lazy_continuation)]
        /// 2x1 subsampled Cb (1) and Cr (2) planes 10 bits per channel.
        S210,
        #[allow(clippy::doc_lazy_continuation)]
        /// Non-subsampled Cb (1) and Cr (2) planes 10 bits per channel.
        S410,
        #[allow(clippy::doc_lazy_continuation)]
        /// 2x2 subsampled Cb (1) and Cr (2) planes 12 bits per channel.
        S012,
        #[allow(clippy::doc_lazy_continuation)]
        /// 2x1 subsampled Cb (1) and Cr (2) planes 12 bits per channel.
        S212,
        #[allow(clippy::doc_lazy_continuation)]
        /// Non-subsampled Cb (1) and Cr (2) planes 12 bits per channel.
        S412,
        #[allow(clippy::doc_lazy_continuation)]
        /// 2x2 subsampled Cb (1) and Cr (2) planes 16 bits per channel.
        S016,
        #[allow(clippy::doc_lazy_continuation)]
        /// 2x1 subsampled Cb (1) and Cr (2) planes 16 bits per channel.
        S216,
        #[allow(clippy::doc_lazy_continuation)]
        /// Non-subsampled Cb (1) and Cr (2) planes 16 bits per channel.
        S416,
        #[allow(clippy::doc_lazy_continuation)]
        /// [31:0] x:Cr:Cb:Y 2:10:10:10 little endian.
        Xvuy2101010,
        #[allow(clippy::doc_lazy_continuation)]
        /// 2x1 subsampled Cr:Cb plane 10 bits per channel packed.
        P230,
        #[allow(clippy::doc_lazy_continuation)]
        T430,
        #[allow(clippy::doc_lazy_continuation)]
        /// 8-bit Y-only.
        Y8,
        #[allow(clippy::doc_lazy_continuation)]
        /// [31:0] x:Y2:Y1:Y0 2:10:10:10 little endian.
        Xyyy2101010,
        /// Fallback variant for undocumented entry values.
        ///
        /// Stored as an i64 to accommodate for both i32 and u32 reprs.
        Other(i64),
    }
    impl ::cosplay_codec::Enumeration<u32> for PixelFormat {
        fn from_repr(repr: u32) -> Self {
            #[allow(clippy::match_single_binding)]
            match repr {
                0 => PixelFormat::Argb8888,
                1 => PixelFormat::Xrgb8888,
                538982467 => PixelFormat::C8,
                943867730 => PixelFormat::Rgb332,
                944916290 => PixelFormat::Bgr233,
                842093144 => PixelFormat::Xrgb4444,
                842089048 => PixelFormat::Xbgr4444,
                842094674 => PixelFormat::Rgbx4444,
                842094658 => PixelFormat::Bgrx4444,
                842093121 => PixelFormat::Argb4444,
                842089025 => PixelFormat::Abgr4444,
                842088786 => PixelFormat::Rgba4444,
                842088770 => PixelFormat::Bgra4444,
                892424792 => PixelFormat::Xrgb1555,
                892420696 => PixelFormat::Xbgr1555,
                892426322 => PixelFormat::Rgbx5551,
                892426306 => PixelFormat::Bgrx5551,
                892424769 => PixelFormat::Argb1555,
                892420673 => PixelFormat::Abgr1555,
                892420434 => PixelFormat::Rgba5551,
                892420418 => PixelFormat::Bgra5551,
                909199186 => PixelFormat::Rgb565,
                909199170 => PixelFormat::Bgr565,
                875710290 => PixelFormat::Rgb888,
                875710274 => PixelFormat::Bgr888,
                875709016 => PixelFormat::Xbgr8888,
                875714642 => PixelFormat::Rgbx8888,
                875714626 => PixelFormat::Bgrx8888,
                875708993 => PixelFormat::Abgr8888,
                875708754 => PixelFormat::Rgba8888,
                875708738 => PixelFormat::Bgra8888,
                808669784 => PixelFormat::Xrgb2101010,
                808665688 => PixelFormat::Xbgr2101010,
                808671314 => PixelFormat::Rgbx1010102,
                808671298 => PixelFormat::Bgrx1010102,
                808669761 => PixelFormat::Argb2101010,
                808665665 => PixelFormat::Abgr2101010,
                808665426 => PixelFormat::Rgba1010102,
                808665410 => PixelFormat::Bgra1010102,
                1448695129 => PixelFormat::Yuyv,
                1431918169 => PixelFormat::Yvyu,
                1498831189 => PixelFormat::Uyvy,
                1498765654 => PixelFormat::Vyuy,
                1448433985 => PixelFormat::Ayuv,
                842094158 => PixelFormat::Nv12,
                825382478 => PixelFormat::Nv21,
                909203022 => PixelFormat::Nv16,
                825644622 => PixelFormat::Nv61,
                961959257 => PixelFormat::Yuv410,
                961893977 => PixelFormat::Yvu410,
                825316697 => PixelFormat::Yuv411,
                825316953 => PixelFormat::Yvu411,
                842093913 => PixelFormat::Yuv420,
                842094169 => PixelFormat::Yvu420,
                909202777 => PixelFormat::Yuv422,
                909203033 => PixelFormat::Yvu422,
                875713881 => PixelFormat::Yuv444,
                875714137 => PixelFormat::Yvu444,
                538982482 => PixelFormat::R8,
                540422482 => PixelFormat::R16,
                943212370 => PixelFormat::Rg88,
                943215175 => PixelFormat::Gr88,
                842221394 => PixelFormat::Rg1616,
                842224199 => PixelFormat::Gr1616,
                1211388504 => PixelFormat::Xrgb16161616f,
                1211384408 => PixelFormat::Xbgr16161616f,
                1211388481 => PixelFormat::Argb16161616f,
                1211384385 => PixelFormat::Abgr16161616f,
                1448434008 => PixelFormat::Xyuv8888,
                875713878 => PixelFormat::Vuy888,
                808670550 => PixelFormat::Vuy101010,
                808530521 => PixelFormat::Y210,
                842084953 => PixelFormat::Y212,
                909193817 => PixelFormat::Y216,
                808531033 => PixelFormat::Y410,
                842085465 => PixelFormat::Y412,
                909194329 => PixelFormat::Y416,
                808670808 => PixelFormat::Xvyu2101010,
                909334104 => PixelFormat::Xvyu1216161616,
                942954072 => PixelFormat::Xvyu16161616,
                810299481 => PixelFormat::Y0l0,
                810299480 => PixelFormat::X0l0,
                843853913 => PixelFormat::Y0l2,
                843853912 => PixelFormat::X0l2,
                942691673 => PixelFormat::Yuv4208bit,
                808539481 => PixelFormat::Yuv42010bit,
                943805016 => PixelFormat::Xrgb8888A8,
                943800920 => PixelFormat::Xbgr8888A8,
                943806546 => PixelFormat::Rgbx8888A8,
                943806530 => PixelFormat::Bgrx8888A8,
                943798354 => PixelFormat::Rgb888A8,
                943798338 => PixelFormat::Bgr888A8,
                943797586 => PixelFormat::Rgb565A8,
                943797570 => PixelFormat::Bgr565A8,
                875714126 => PixelFormat::Nv24,
                842290766 => PixelFormat::Nv42,
                808530512 => PixelFormat::P210,
                808530000 => PixelFormat::P010,
                842084432 => PixelFormat::P012,
                909193296 => PixelFormat::P016,
                808534593 => PixelFormat::Axbxgxrx106106106106,
                892425806 => PixelFormat::Nv15,
                808531025 => PixelFormat::Q410,
                825242705 => PixelFormat::Q401,
                942953048 => PixelFormat::Xrgb16161616,
                942948952 => PixelFormat::Xbgr16161616,
                942953025 => PixelFormat::Argb16161616,
                942948929 => PixelFormat::Abgr16161616,
                538980675 => PixelFormat::C1,
                538980931 => PixelFormat::C2,
                538981443 => PixelFormat::C4,
                538980676 => PixelFormat::D1,
                538980932 => PixelFormat::D2,
                538981444 => PixelFormat::D4,
                538982468 => PixelFormat::D8,
                538980690 => PixelFormat::R1,
                538980946 => PixelFormat::R2,
                538981458 => PixelFormat::R4,
                540029266 => PixelFormat::R10,
                540160338 => PixelFormat::R12,
                1498764865 => PixelFormat::Avuy8888,
                1498764888 => PixelFormat::Xvuy8888,
                808661072 => PixelFormat::P030,
                942950226 => PixelFormat::Rgb161616,
                942950210 => PixelFormat::Bgr161616,
                1210064978 => PixelFormat::R16f,
                1210077767 => PixelFormat::Gr1616f,
                1213351746 => PixelFormat::Bgr161616f,
                1176510546 => PixelFormat::R32f,
                1176523335 => PixelFormat::Gr3232f,
                1179797314 => PixelFormat::Bgr323232f,
                1178092097 => PixelFormat::Abgr32323232f,
                808605262 => PixelFormat::Nv20,
                808670798 => PixelFormat::Nv30,
                808530003 => PixelFormat::S010,
                808530515 => PixelFormat::S210,
                808531027 => PixelFormat::S410,
                842084435 => PixelFormat::S012,
                842084947 => PixelFormat::S212,
                842085459 => PixelFormat::S412,
                909193299 => PixelFormat::S016,
                909193811 => PixelFormat::S216,
                909194323 => PixelFormat::S416,
                808671576 => PixelFormat::Xvuy2101010,
                808661584 => PixelFormat::P230,
                808662100 => PixelFormat::T430,
                1497715271 => PixelFormat::Y8,
                876695641 => PixelFormat::Xyyy2101010,
                other => PixelFormat::Other(other as i64),
            }
        }
        fn to_repr(&self) -> u32 {
            match self {
                PixelFormat::Argb8888 => 0,
                PixelFormat::Xrgb8888 => 1,
                PixelFormat::C8 => 538982467,
                PixelFormat::Rgb332 => 943867730,
                PixelFormat::Bgr233 => 944916290,
                PixelFormat::Xrgb4444 => 842093144,
                PixelFormat::Xbgr4444 => 842089048,
                PixelFormat::Rgbx4444 => 842094674,
                PixelFormat::Bgrx4444 => 842094658,
                PixelFormat::Argb4444 => 842093121,
                PixelFormat::Abgr4444 => 842089025,
                PixelFormat::Rgba4444 => 842088786,
                PixelFormat::Bgra4444 => 842088770,
                PixelFormat::Xrgb1555 => 892424792,
                PixelFormat::Xbgr1555 => 892420696,
                PixelFormat::Rgbx5551 => 892426322,
                PixelFormat::Bgrx5551 => 892426306,
                PixelFormat::Argb1555 => 892424769,
                PixelFormat::Abgr1555 => 892420673,
                PixelFormat::Rgba5551 => 892420434,
                PixelFormat::Bgra5551 => 892420418,
                PixelFormat::Rgb565 => 909199186,
                PixelFormat::Bgr565 => 909199170,
                PixelFormat::Rgb888 => 875710290,
                PixelFormat::Bgr888 => 875710274,
                PixelFormat::Xbgr8888 => 875709016,
                PixelFormat::Rgbx8888 => 875714642,
                PixelFormat::Bgrx8888 => 875714626,
                PixelFormat::Abgr8888 => 875708993,
                PixelFormat::Rgba8888 => 875708754,
                PixelFormat::Bgra8888 => 875708738,
                PixelFormat::Xrgb2101010 => 808669784,
                PixelFormat::Xbgr2101010 => 808665688,
                PixelFormat::Rgbx1010102 => 808671314,
                PixelFormat::Bgrx1010102 => 808671298,
                PixelFormat::Argb2101010 => 808669761,
                PixelFormat::Abgr2101010 => 808665665,
                PixelFormat::Rgba1010102 => 808665426,
                PixelFormat::Bgra1010102 => 808665410,
                PixelFormat::Yuyv => 1448695129,
                PixelFormat::Yvyu => 1431918169,
                PixelFormat::Uyvy => 1498831189,
                PixelFormat::Vyuy => 1498765654,
                PixelFormat::Ayuv => 1448433985,
                PixelFormat::Nv12 => 842094158,
                PixelFormat::Nv21 => 825382478,
                PixelFormat::Nv16 => 909203022,
                PixelFormat::Nv61 => 825644622,
                PixelFormat::Yuv410 => 961959257,
                PixelFormat::Yvu410 => 961893977,
                PixelFormat::Yuv411 => 825316697,
                PixelFormat::Yvu411 => 825316953,
                PixelFormat::Yuv420 => 842093913,
                PixelFormat::Yvu420 => 842094169,
                PixelFormat::Yuv422 => 909202777,
                PixelFormat::Yvu422 => 909203033,
                PixelFormat::Yuv444 => 875713881,
                PixelFormat::Yvu444 => 875714137,
                PixelFormat::R8 => 538982482,
                PixelFormat::R16 => 540422482,
                PixelFormat::Rg88 => 943212370,
                PixelFormat::Gr88 => 943215175,
                PixelFormat::Rg1616 => 842221394,
                PixelFormat::Gr1616 => 842224199,
                PixelFormat::Xrgb16161616f => 1211388504,
                PixelFormat::Xbgr16161616f => 1211384408,
                PixelFormat::Argb16161616f => 1211388481,
                PixelFormat::Abgr16161616f => 1211384385,
                PixelFormat::Xyuv8888 => 1448434008,
                PixelFormat::Vuy888 => 875713878,
                PixelFormat::Vuy101010 => 808670550,
                PixelFormat::Y210 => 808530521,
                PixelFormat::Y212 => 842084953,
                PixelFormat::Y216 => 909193817,
                PixelFormat::Y410 => 808531033,
                PixelFormat::Y412 => 842085465,
                PixelFormat::Y416 => 909194329,
                PixelFormat::Xvyu2101010 => 808670808,
                PixelFormat::Xvyu1216161616 => 909334104,
                PixelFormat::Xvyu16161616 => 942954072,
                PixelFormat::Y0l0 => 810299481,
                PixelFormat::X0l0 => 810299480,
                PixelFormat::Y0l2 => 843853913,
                PixelFormat::X0l2 => 843853912,
                PixelFormat::Yuv4208bit => 942691673,
                PixelFormat::Yuv42010bit => 808539481,
                PixelFormat::Xrgb8888A8 => 943805016,
                PixelFormat::Xbgr8888A8 => 943800920,
                PixelFormat::Rgbx8888A8 => 943806546,
                PixelFormat::Bgrx8888A8 => 943806530,
                PixelFormat::Rgb888A8 => 943798354,
                PixelFormat::Bgr888A8 => 943798338,
                PixelFormat::Rgb565A8 => 943797586,
                PixelFormat::Bgr565A8 => 943797570,
                PixelFormat::Nv24 => 875714126,
                PixelFormat::Nv42 => 842290766,
                PixelFormat::P210 => 808530512,
                PixelFormat::P010 => 808530000,
                PixelFormat::P012 => 842084432,
                PixelFormat::P016 => 909193296,
                PixelFormat::Axbxgxrx106106106106 => 808534593,
                PixelFormat::Nv15 => 892425806,
                PixelFormat::Q410 => 808531025,
                PixelFormat::Q401 => 825242705,
                PixelFormat::Xrgb16161616 => 942953048,
                PixelFormat::Xbgr16161616 => 942948952,
                PixelFormat::Argb16161616 => 942953025,
                PixelFormat::Abgr16161616 => 942948929,
                PixelFormat::C1 => 538980675,
                PixelFormat::C2 => 538980931,
                PixelFormat::C4 => 538981443,
                PixelFormat::D1 => 538980676,
                PixelFormat::D2 => 538980932,
                PixelFormat::D4 => 538981444,
                PixelFormat::D8 => 538982468,
                PixelFormat::R1 => 538980690,
                PixelFormat::R2 => 538980946,
                PixelFormat::R4 => 538981458,
                PixelFormat::R10 => 540029266,
                PixelFormat::R12 => 540160338,
                PixelFormat::Avuy8888 => 1498764865,
                PixelFormat::Xvuy8888 => 1498764888,
                PixelFormat::P030 => 808661072,
                PixelFormat::Rgb161616 => 942950226,
                PixelFormat::Bgr161616 => 942950210,
                PixelFormat::R16f => 1210064978,
                PixelFormat::Gr1616f => 1210077767,
                PixelFormat::Bgr161616f => 1213351746,
                PixelFormat::R32f => 1176510546,
                PixelFormat::Gr3232f => 1176523335,
                PixelFormat::Bgr323232f => 1179797314,
                PixelFormat::Abgr32323232f => 1178092097,
                PixelFormat::Nv20 => 808605262,
                PixelFormat::Nv30 => 808670798,
                PixelFormat::S010 => 808530003,
                PixelFormat::S210 => 808530515,
                PixelFormat::S410 => 808531027,
                PixelFormat::S012 => 842084435,
                PixelFormat::S212 => 842084947,
                PixelFormat::S412 => 842085459,
                PixelFormat::S016 => 909193299,
                PixelFormat::S216 => 909193811,
                PixelFormat::S416 => 909194323,
                PixelFormat::Xvuy2101010 => 808671576,
                PixelFormat::P230 => 808661584,
                PixelFormat::T430 => 808662100,
                PixelFormat::Y8 => 1497715271,
                PixelFormat::Xyyy2101010 => 876695641,
                PixelFormat::Other(other) => *other as u32,
            }
        }
    }
    impl ::cosplay_codec::Enumeration<i32> for PixelFormat {
        fn from_repr(repr: i32) -> Self {
            #[allow(clippy::match_single_binding)]
            match repr {
                0 => PixelFormat::Argb8888,
                1 => PixelFormat::Xrgb8888,
                538982467 => PixelFormat::C8,
                943867730 => PixelFormat::Rgb332,
                944916290 => PixelFormat::Bgr233,
                842093144 => PixelFormat::Xrgb4444,
                842089048 => PixelFormat::Xbgr4444,
                842094674 => PixelFormat::Rgbx4444,
                842094658 => PixelFormat::Bgrx4444,
                842093121 => PixelFormat::Argb4444,
                842089025 => PixelFormat::Abgr4444,
                842088786 => PixelFormat::Rgba4444,
                842088770 => PixelFormat::Bgra4444,
                892424792 => PixelFormat::Xrgb1555,
                892420696 => PixelFormat::Xbgr1555,
                892426322 => PixelFormat::Rgbx5551,
                892426306 => PixelFormat::Bgrx5551,
                892424769 => PixelFormat::Argb1555,
                892420673 => PixelFormat::Abgr1555,
                892420434 => PixelFormat::Rgba5551,
                892420418 => PixelFormat::Bgra5551,
                909199186 => PixelFormat::Rgb565,
                909199170 => PixelFormat::Bgr565,
                875710290 => PixelFormat::Rgb888,
                875710274 => PixelFormat::Bgr888,
                875709016 => PixelFormat::Xbgr8888,
                875714642 => PixelFormat::Rgbx8888,
                875714626 => PixelFormat::Bgrx8888,
                875708993 => PixelFormat::Abgr8888,
                875708754 => PixelFormat::Rgba8888,
                875708738 => PixelFormat::Bgra8888,
                808669784 => PixelFormat::Xrgb2101010,
                808665688 => PixelFormat::Xbgr2101010,
                808671314 => PixelFormat::Rgbx1010102,
                808671298 => PixelFormat::Bgrx1010102,
                808669761 => PixelFormat::Argb2101010,
                808665665 => PixelFormat::Abgr2101010,
                808665426 => PixelFormat::Rgba1010102,
                808665410 => PixelFormat::Bgra1010102,
                1448695129 => PixelFormat::Yuyv,
                1431918169 => PixelFormat::Yvyu,
                1498831189 => PixelFormat::Uyvy,
                1498765654 => PixelFormat::Vyuy,
                1448433985 => PixelFormat::Ayuv,
                842094158 => PixelFormat::Nv12,
                825382478 => PixelFormat::Nv21,
                909203022 => PixelFormat::Nv16,
                825644622 => PixelFormat::Nv61,
                961959257 => PixelFormat::Yuv410,
                961893977 => PixelFormat::Yvu410,
                825316697 => PixelFormat::Yuv411,
                825316953 => PixelFormat::Yvu411,
                842093913 => PixelFormat::Yuv420,
                842094169 => PixelFormat::Yvu420,
                909202777 => PixelFormat::Yuv422,
                909203033 => PixelFormat::Yvu422,
                875713881 => PixelFormat::Yuv444,
                875714137 => PixelFormat::Yvu444,
                538982482 => PixelFormat::R8,
                540422482 => PixelFormat::R16,
                943212370 => PixelFormat::Rg88,
                943215175 => PixelFormat::Gr88,
                842221394 => PixelFormat::Rg1616,
                842224199 => PixelFormat::Gr1616,
                1211388504 => PixelFormat::Xrgb16161616f,
                1211384408 => PixelFormat::Xbgr16161616f,
                1211388481 => PixelFormat::Argb16161616f,
                1211384385 => PixelFormat::Abgr16161616f,
                1448434008 => PixelFormat::Xyuv8888,
                875713878 => PixelFormat::Vuy888,
                808670550 => PixelFormat::Vuy101010,
                808530521 => PixelFormat::Y210,
                842084953 => PixelFormat::Y212,
                909193817 => PixelFormat::Y216,
                808531033 => PixelFormat::Y410,
                842085465 => PixelFormat::Y412,
                909194329 => PixelFormat::Y416,
                808670808 => PixelFormat::Xvyu2101010,
                909334104 => PixelFormat::Xvyu1216161616,
                942954072 => PixelFormat::Xvyu16161616,
                810299481 => PixelFormat::Y0l0,
                810299480 => PixelFormat::X0l0,
                843853913 => PixelFormat::Y0l2,
                843853912 => PixelFormat::X0l2,
                942691673 => PixelFormat::Yuv4208bit,
                808539481 => PixelFormat::Yuv42010bit,
                943805016 => PixelFormat::Xrgb8888A8,
                943800920 => PixelFormat::Xbgr8888A8,
                943806546 => PixelFormat::Rgbx8888A8,
                943806530 => PixelFormat::Bgrx8888A8,
                943798354 => PixelFormat::Rgb888A8,
                943798338 => PixelFormat::Bgr888A8,
                943797586 => PixelFormat::Rgb565A8,
                943797570 => PixelFormat::Bgr565A8,
                875714126 => PixelFormat::Nv24,
                842290766 => PixelFormat::Nv42,
                808530512 => PixelFormat::P210,
                808530000 => PixelFormat::P010,
                842084432 => PixelFormat::P012,
                909193296 => PixelFormat::P016,
                808534593 => PixelFormat::Axbxgxrx106106106106,
                892425806 => PixelFormat::Nv15,
                808531025 => PixelFormat::Q410,
                825242705 => PixelFormat::Q401,
                942953048 => PixelFormat::Xrgb16161616,
                942948952 => PixelFormat::Xbgr16161616,
                942953025 => PixelFormat::Argb16161616,
                942948929 => PixelFormat::Abgr16161616,
                538980675 => PixelFormat::C1,
                538980931 => PixelFormat::C2,
                538981443 => PixelFormat::C4,
                538980676 => PixelFormat::D1,
                538980932 => PixelFormat::D2,
                538981444 => PixelFormat::D4,
                538982468 => PixelFormat::D8,
                538980690 => PixelFormat::R1,
                538980946 => PixelFormat::R2,
                538981458 => PixelFormat::R4,
                540029266 => PixelFormat::R10,
                540160338 => PixelFormat::R12,
                1498764865 => PixelFormat::Avuy8888,
                1498764888 => PixelFormat::Xvuy8888,
                808661072 => PixelFormat::P030,
                942950226 => PixelFormat::Rgb161616,
                942950210 => PixelFormat::Bgr161616,
                1210064978 => PixelFormat::R16f,
                1210077767 => PixelFormat::Gr1616f,
                1213351746 => PixelFormat::Bgr161616f,
                1176510546 => PixelFormat::R32f,
                1176523335 => PixelFormat::Gr3232f,
                1179797314 => PixelFormat::Bgr323232f,
                1178092097 => PixelFormat::Abgr32323232f,
                808605262 => PixelFormat::Nv20,
                808670798 => PixelFormat::Nv30,
                808530003 => PixelFormat::S010,
                808530515 => PixelFormat::S210,
                808531027 => PixelFormat::S410,
                842084435 => PixelFormat::S012,
                842084947 => PixelFormat::S212,
                842085459 => PixelFormat::S412,
                909193299 => PixelFormat::S016,
                909193811 => PixelFormat::S216,
                909194323 => PixelFormat::S416,
                808671576 => PixelFormat::Xvuy2101010,
                808661584 => PixelFormat::P230,
                808662100 => PixelFormat::T430,
                1497715271 => PixelFormat::Y8,
                876695641 => PixelFormat::Xyyy2101010,
                other => PixelFormat::Other(other as i64),
            }
        }
        fn to_repr(&self) -> i32 {
            match self {
                PixelFormat::Argb8888 => 0,
                PixelFormat::Xrgb8888 => 1,
                PixelFormat::C8 => 538982467,
                PixelFormat::Rgb332 => 943867730,
                PixelFormat::Bgr233 => 944916290,
                PixelFormat::Xrgb4444 => 842093144,
                PixelFormat::Xbgr4444 => 842089048,
                PixelFormat::Rgbx4444 => 842094674,
                PixelFormat::Bgrx4444 => 842094658,
                PixelFormat::Argb4444 => 842093121,
                PixelFormat::Abgr4444 => 842089025,
                PixelFormat::Rgba4444 => 842088786,
                PixelFormat::Bgra4444 => 842088770,
                PixelFormat::Xrgb1555 => 892424792,
                PixelFormat::Xbgr1555 => 892420696,
                PixelFormat::Rgbx5551 => 892426322,
                PixelFormat::Bgrx5551 => 892426306,
                PixelFormat::Argb1555 => 892424769,
                PixelFormat::Abgr1555 => 892420673,
                PixelFormat::Rgba5551 => 892420434,
                PixelFormat::Bgra5551 => 892420418,
                PixelFormat::Rgb565 => 909199186,
                PixelFormat::Bgr565 => 909199170,
                PixelFormat::Rgb888 => 875710290,
                PixelFormat::Bgr888 => 875710274,
                PixelFormat::Xbgr8888 => 875709016,
                PixelFormat::Rgbx8888 => 875714642,
                PixelFormat::Bgrx8888 => 875714626,
                PixelFormat::Abgr8888 => 875708993,
                PixelFormat::Rgba8888 => 875708754,
                PixelFormat::Bgra8888 => 875708738,
                PixelFormat::Xrgb2101010 => 808669784,
                PixelFormat::Xbgr2101010 => 808665688,
                PixelFormat::Rgbx1010102 => 808671314,
                PixelFormat::Bgrx1010102 => 808671298,
                PixelFormat::Argb2101010 => 808669761,
                PixelFormat::Abgr2101010 => 808665665,
                PixelFormat::Rgba1010102 => 808665426,
                PixelFormat::Bgra1010102 => 808665410,
                PixelFormat::Yuyv => 1448695129,
                PixelFormat::Yvyu => 1431918169,
                PixelFormat::Uyvy => 1498831189,
                PixelFormat::Vyuy => 1498765654,
                PixelFormat::Ayuv => 1448433985,
                PixelFormat::Nv12 => 842094158,
                PixelFormat::Nv21 => 825382478,
                PixelFormat::Nv16 => 909203022,
                PixelFormat::Nv61 => 825644622,
                PixelFormat::Yuv410 => 961959257,
                PixelFormat::Yvu410 => 961893977,
                PixelFormat::Yuv411 => 825316697,
                PixelFormat::Yvu411 => 825316953,
                PixelFormat::Yuv420 => 842093913,
                PixelFormat::Yvu420 => 842094169,
                PixelFormat::Yuv422 => 909202777,
                PixelFormat::Yvu422 => 909203033,
                PixelFormat::Yuv444 => 875713881,
                PixelFormat::Yvu444 => 875714137,
                PixelFormat::R8 => 538982482,
                PixelFormat::R16 => 540422482,
                PixelFormat::Rg88 => 943212370,
                PixelFormat::Gr88 => 943215175,
                PixelFormat::Rg1616 => 842221394,
                PixelFormat::Gr1616 => 842224199,
                PixelFormat::Xrgb16161616f => 1211388504,
                PixelFormat::Xbgr16161616f => 1211384408,
                PixelFormat::Argb16161616f => 1211388481,
                PixelFormat::Abgr16161616f => 1211384385,
                PixelFormat::Xyuv8888 => 1448434008,
                PixelFormat::Vuy888 => 875713878,
                PixelFormat::Vuy101010 => 808670550,
                PixelFormat::Y210 => 808530521,
                PixelFormat::Y212 => 842084953,
                PixelFormat::Y216 => 909193817,
                PixelFormat::Y410 => 808531033,
                PixelFormat::Y412 => 842085465,
                PixelFormat::Y416 => 909194329,
                PixelFormat::Xvyu2101010 => 808670808,
                PixelFormat::Xvyu1216161616 => 909334104,
                PixelFormat::Xvyu16161616 => 942954072,
                PixelFormat::Y0l0 => 810299481,
                PixelFormat::X0l0 => 810299480,
                PixelFormat::Y0l2 => 843853913,
                PixelFormat::X0l2 => 843853912,
                PixelFormat::Yuv4208bit => 942691673,
                PixelFormat::Yuv42010bit => 808539481,
                PixelFormat::Xrgb8888A8 => 943805016,
                PixelFormat::Xbgr8888A8 => 943800920,
                PixelFormat::Rgbx8888A8 => 943806546,
                PixelFormat::Bgrx8888A8 => 943806530,
                PixelFormat::Rgb888A8 => 943798354,
                PixelFormat::Bgr888A8 => 943798338,
                PixelFormat::Rgb565A8 => 943797586,
                PixelFormat::Bgr565A8 => 943797570,
                PixelFormat::Nv24 => 875714126,
                PixelFormat::Nv42 => 842290766,
                PixelFormat::P210 => 808530512,
                PixelFormat::P010 => 808530000,
                PixelFormat::P012 => 842084432,
                PixelFormat::P016 => 909193296,
                PixelFormat::Axbxgxrx106106106106 => 808534593,
                PixelFormat::Nv15 => 892425806,
                PixelFormat::Q410 => 808531025,
                PixelFormat::Q401 => 825242705,
                PixelFormat::Xrgb16161616 => 942953048,
                PixelFormat::Xbgr16161616 => 942948952,
                PixelFormat::Argb16161616 => 942953025,
                PixelFormat::Abgr16161616 => 942948929,
                PixelFormat::C1 => 538980675,
                PixelFormat::C2 => 538980931,
                PixelFormat::C4 => 538981443,
                PixelFormat::D1 => 538980676,
                PixelFormat::D2 => 538980932,
                PixelFormat::D4 => 538981444,
                PixelFormat::D8 => 538982468,
                PixelFormat::R1 => 538980690,
                PixelFormat::R2 => 538980946,
                PixelFormat::R4 => 538981458,
                PixelFormat::R10 => 540029266,
                PixelFormat::R12 => 540160338,
                PixelFormat::Avuy8888 => 1498764865,
                PixelFormat::Xvuy8888 => 1498764888,
                PixelFormat::P030 => 808661072,
                PixelFormat::Rgb161616 => 942950226,
                PixelFormat::Bgr161616 => 942950210,
                PixelFormat::R16f => 1210064978,
                PixelFormat::Gr1616f => 1210077767,
                PixelFormat::Bgr161616f => 1213351746,
                PixelFormat::R32f => 1176510546,
                PixelFormat::Gr3232f => 1176523335,
                PixelFormat::Bgr323232f => 1179797314,
                PixelFormat::Abgr32323232f => 1178092097,
                PixelFormat::Nv20 => 808605262,
                PixelFormat::Nv30 => 808670798,
                PixelFormat::S010 => 808530003,
                PixelFormat::S210 => 808530515,
                PixelFormat::S410 => 808531027,
                PixelFormat::S012 => 842084435,
                PixelFormat::S212 => 842084947,
                PixelFormat::S412 => 842085459,
                PixelFormat::S016 => 909193299,
                PixelFormat::S216 => 909193811,
                PixelFormat::S416 => 909194323,
                PixelFormat::Xvuy2101010 => 808671576,
                PixelFormat::P230 => 808661584,
                PixelFormat::T430 => 808662100,
                PixelFormat::Y8 => 1497715271,
                PixelFormat::Xyyy2101010 => 876695641,
                PixelFormat::Other(other) => *other as i32,
            }
        }
    }
}
pub mod wl_buffer {
    #[allow(clippy::doc_lazy_continuation)]
    /// Content for a wl_surface.
    ///
    /// A buffer provides the content for a wl_surface. Buffers are
    /// created through factory interfaces such as wl_shm, wp_linux_buffer_params
    /// (from the linux-dmabuf protocol extension) or similar. It has a width and
    /// a height and can be attached to a wl_surface, but the mechanism by which a
    /// client provides and updates the contents is defined by the buffer factory
    /// interface.
    ///
    /// Color channels are assumed to be electrical rather than optical (in other
    /// words, encoded with a transfer function) unless otherwise specified. If
    /// the buffer uses a format that has an alpha channel, the alpha channel is
    /// assumed to be premultiplied into the electrical color channel values
    /// (after transfer function encoding) unless otherwise specified.
    ///
    /// Note, because wl_buffer objects are created from multiple independent
    /// factory interfaces, the wl_buffer interface is frozen at version 1.
    pub struct WlBuffer;
    impl ::cosplay_codec::Interface for WlBuffer {
        const NAME: &str = "wl_buffer";
        const VERSION: u32 = 1u32;
        const FROZEN: bool = true;
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Destroy a buffer.
    ///
    /// Destroy a buffer. If and how you need to release the backing
    /// storage is defined by the buffer factory interface.
    ///
    /// For possible side-effects to a surface, see wl_surface.attach.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Destroy;
    impl ::cosplay_codec::Message for Destroy {
        type Interface = WlBuffer;
        const OP_CODE: u16 = 0u16;
        const NAME: &str = "destroy";
    }
    impl ::cosplay_codec::EncodeMessage for Destroy {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {}
    }
    impl ::cosplay_codec::DecodeMessage for Destroy {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self)
        }
    }
    impl ::cosplay_codec::ReleaseRequest for WlBuffer {
        type Message = Destroy;
        fn message() -> Self::Message {
            Destroy
        }
    }
    #[derive(Debug)]
    pub enum WlBufferRequest {
        Destroy(Destroy),
    }
    impl ::cosplay_codec::Inbound<::cosplay_codec::Request> for WlBuffer {
        type Enum = WlBufferRequest;
        fn from_opaque(
            message: ::cosplay_codec::OpaqueMessage,
        ) -> Result<Self::Enum, ::cosplay_codec::IntoInboundError> {
            #[allow(clippy::match_single_binding)]
            match message.opcode() {
                <Destroy as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlBufferRequest::Destroy)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<Destroy>,
                        )
                }
                _ => Err(::cosplay_codec::IntoInboundError::UnknownOpcode(message)),
            }
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Compositor releases buffer.
    ///
    /// Sent when this wl_buffer is no longer used by the compositor.
    ///
    /// For more information on when release events may or may not be sent,
    /// and what consequences it has, please see the description of
    /// wl_surface.attach.
    ///
    /// If a client receives a release event before the frame callback
    /// requested in the same wl_surface.commit that attaches this
    /// wl_buffer to a surface, then the client is immediately free to
    /// reuse the buffer and its backing storage, and does not need a
    /// second buffer for the next surface content update. Typically
    /// this is possible, when the compositor maintains a copy of the
    /// wl_surface contents, e.g. as a GL texture. This is an important
    /// optimization for GL(ES) compositors with wl_shm clients.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Release;
    impl ::cosplay_codec::Message for Release {
        type Interface = WlBuffer;
        const OP_CODE: u16 = 0u16;
        const NAME: &str = "release";
    }
    impl ::cosplay_codec::EncodeMessage for Release {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {}
    }
    impl ::cosplay_codec::DecodeMessage for Release {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self)
        }
    }
    #[derive(Debug)]
    pub enum WlBufferEvent {
        Release(Release),
    }
    impl ::cosplay_codec::Inbound<::cosplay_codec::Event> for WlBuffer {
        type Enum = WlBufferEvent;
        fn from_opaque(
            message: ::cosplay_codec::OpaqueMessage,
        ) -> Result<Self::Enum, ::cosplay_codec::IntoInboundError> {
            #[allow(clippy::match_single_binding)]
            match message.opcode() {
                <Release as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlBufferEvent::Release)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<Release>,
                        )
                }
                _ => Err(::cosplay_codec::IntoInboundError::UnknownOpcode(message)),
            }
        }
    }
}
pub mod wl_data_offer {
    #[allow(clippy::doc_lazy_continuation)]
    /// Offer to transfer data.
    ///
    /// A wl_data_offer represents a piece of data offered for transfer
    /// by another client (the source client).  It is used by the
    /// copy-and-paste and drag-and-drop mechanisms.  The offer
    /// describes the different mime types that the data can be
    /// converted to and provides the mechanism for transferring the
    /// data directly from the source client.
    pub struct WlDataOffer;
    impl ::cosplay_codec::Interface for WlDataOffer {
        const NAME: &str = "wl_data_offer";
        const VERSION: u32 = 4u32;
        const FROZEN: bool = false;
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Accept one of the offered mime types.
    ///
    /// Indicate that the client can accept the given mime type, or
    /// NULL for not accepted.
    ///
    /// For objects of version 2 or older, this request is used by the
    /// client to give feedback whether the client can receive the given
    /// mime type, or NULL if none is accepted; the feedback does not
    /// determine whether the drag-and-drop operation succeeds or not.
    ///
    /// For objects of version 3 or newer, this request determines the
    /// final result of the drag-and-drop operation. If the end result
    /// is that no mime types were accepted, the drag-and-drop operation
    /// will be cancelled and the corresponding drag source will receive
    /// wl_data_source.cancelled. Clients may still use this event in
    /// conjunction with wl_data_source.action for feedback.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Accept {
        #[allow(clippy::doc_lazy_continuation)]
        /// Serial number of the accept request.
        pub serial: u32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Mime type accepted by the client.
        pub mime_type: ::std::option::Option<::std::string::String>,
    }
    impl ::cosplay_codec::Message for Accept {
        type Interface = WlDataOffer;
        const OP_CODE: u16 = 0u16;
        const NAME: &str = "accept";
    }
    impl ::cosplay_codec::EncodeMessage for Accept {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.serial, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.mime_type, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for Accept {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                serial: ::cosplay_codec::ParseArgument::parse(_bag)?,
                mime_type: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Request that the data is transferred.
    ///
    /// To transfer the offered data, the client issues this request
    /// and indicates the mime type it wants to receive.  The transfer
    /// happens through the passed file descriptor (typically created
    /// with the pipe system call).  The source client writes the data
    /// in the mime type representation requested and then closes the
    /// file descriptor.
    ///
    /// The receiving client reads from the read end of the pipe until
    /// EOF and then closes its end, at which point the transfer is
    /// complete.
    ///
    /// This request may happen multiple times for different mime types,
    /// both before and after wl_data_device.drop. Drag-and-drop destination
    /// clients may preemptively fetch data or examine it more closely to
    /// determine acceptance.
    #[derive(Debug)]
    pub struct Receive {
        #[allow(clippy::doc_lazy_continuation)]
        /// Mime type desired by receiver.
        pub mime_type: ::std::string::String,
        #[allow(clippy::doc_lazy_continuation)]
        /// File descriptor for data transfer.
        pub fd: ::std::sync::Arc<::std::os::fd::OwnedFd>,
    }
    impl ::cosplay_codec::Message for Receive {
        type Interface = WlDataOffer;
        const OP_CODE: u16 = 1u16;
        const NAME: &str = "receive";
    }
    impl ::cosplay_codec::EncodeMessage for Receive {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.mime_type, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.fd, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for Receive {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                mime_type: ::cosplay_codec::ParseArgument::parse(_bag)?,
                fd: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Destroy data offer.
    ///
    /// Destroy the data offer.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Destroy;
    impl ::cosplay_codec::Message for Destroy {
        type Interface = WlDataOffer;
        const OP_CODE: u16 = 2u16;
        const NAME: &str = "destroy";
    }
    impl ::cosplay_codec::EncodeMessage for Destroy {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {}
    }
    impl ::cosplay_codec::DecodeMessage for Destroy {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self)
        }
    }
    impl ::cosplay_codec::ReleaseRequest for WlDataOffer {
        type Message = Destroy;
        fn message() -> Self::Message {
            Destroy
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// The offer will no longer be used.
    ///
    /// Notifies the compositor that the drag destination successfully
    /// finished the drag-and-drop operation.
    ///
    /// Upon receiving this request, the compositor will emit
    /// wl_data_source.dnd_finished on the drag source client.
    ///
    /// It is a client error to perform other requests than
    /// wl_data_offer.destroy after this one. It is also an error to perform
    /// this request after a NULL mime type has been set in
    /// wl_data_offer.accept or no action was received through
    /// wl_data_offer.action.
    ///
    /// If wl_data_offer.finish request is received for a non drag and drop
    /// operation, the invalid_finish protocol error is raised.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Finish;
    impl ::cosplay_codec::Message for Finish {
        type Interface = WlDataOffer;
        const OP_CODE: u16 = 3u16;
        const NAME: &str = "finish";
    }
    impl ::cosplay_codec::EncodeMessage for Finish {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {}
    }
    impl ::cosplay_codec::DecodeMessage for Finish {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self)
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Set the available/preferred drag-and-drop actions.
    ///
    /// Sets the actions that the destination side client supports for
    /// this operation. This request may trigger the emission of
    /// wl_data_source.action and wl_data_offer.action events if the compositor
    /// needs to change the selected action.
    ///
    /// This request can be called multiple times throughout the
    /// drag-and-drop operation, typically in response to wl_data_device.enter
    /// or wl_data_device.motion events.
    ///
    /// This request determines the final result of the drag-and-drop
    /// operation. If the end result is that no action is accepted,
    /// the drag source will receive wl_data_source.cancelled.
    ///
    /// The dnd_actions argument must contain only values expressed in the
    /// wl_data_device_manager.dnd_actions enum, and the preferred_action
    /// argument must only contain one of those values set, otherwise it
    /// will result in a protocol error.
    ///
    /// While managing an "ask" action, the destination drag-and-drop client
    /// may perform further wl_data_offer.receive requests, and is expected
    /// to perform one last wl_data_offer.set_actions request with a preferred
    /// action other than "ask" (and optionally wl_data_offer.accept) before
    /// requesting wl_data_offer.finish, in order to convey the action selected
    /// by the user. If the preferred action is not in the
    /// wl_data_offer.source_actions mask, an error will be raised.
    ///
    /// If the "ask" action is dismissed (e.g. user cancellation), the client
    /// is expected to perform wl_data_offer.destroy right away.
    ///
    /// This request can only be made on drag-and-drop offers, a protocol error
    /// will be raised otherwise.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct SetActions {
        #[allow(clippy::doc_lazy_continuation)]
        /// Actions supported by the destination client.
        pub dnd_actions: ::cosplay_codec::EnumArg<
            crate::wl_data_device_manager::DndAction,
            u32,
        >,
        #[allow(clippy::doc_lazy_continuation)]
        /// Action preferred by the destination client.
        pub preferred_action: ::cosplay_codec::EnumArg<
            crate::wl_data_device_manager::DndAction,
            u32,
        >,
    }
    impl ::cosplay_codec::Message for SetActions {
        type Interface = WlDataOffer;
        const OP_CODE: u16 = 4u16;
        const NAME: &str = "set_actions";
    }
    impl ::cosplay_codec::EncodeMessage for SetActions {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.dnd_actions, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.preferred_action, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for SetActions {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                dnd_actions: ::cosplay_codec::ParseArgument::parse(_bag)?,
                preferred_action: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[derive(Debug)]
    pub enum WlDataOfferRequest {
        Accept(Accept),
        Receive(Receive),
        Destroy(Destroy),
        Finish(Finish),
        SetActions(SetActions),
    }
    impl ::cosplay_codec::Inbound<::cosplay_codec::Request> for WlDataOffer {
        type Enum = WlDataOfferRequest;
        fn from_opaque(
            message: ::cosplay_codec::OpaqueMessage,
        ) -> Result<Self::Enum, ::cosplay_codec::IntoInboundError> {
            #[allow(clippy::match_single_binding)]
            match message.opcode() {
                <Accept as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlDataOfferRequest::Accept)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<Accept>,
                        )
                }
                <Receive as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlDataOfferRequest::Receive)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<Receive>,
                        )
                }
                <Destroy as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlDataOfferRequest::Destroy)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<Destroy>,
                        )
                }
                <Finish as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlDataOfferRequest::Finish)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<Finish>,
                        )
                }
                <SetActions as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlDataOfferRequest::SetActions)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<SetActions>,
                        )
                }
                _ => Err(::cosplay_codec::IntoInboundError::UnknownOpcode(message)),
            }
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Advertise offered mime type.
    ///
    /// Sent immediately after creating the wl_data_offer object.  One
    /// event per offered mime type.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Offer {
        #[allow(clippy::doc_lazy_continuation)]
        /// Offered mime type.
        pub mime_type: ::std::string::String,
    }
    impl ::cosplay_codec::Message for Offer {
        type Interface = WlDataOffer;
        const OP_CODE: u16 = 0u16;
        const NAME: &str = "offer";
    }
    impl ::cosplay_codec::EncodeMessage for Offer {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.mime_type, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for Offer {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                mime_type: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Notify the source-side available actions.
    ///
    /// This event indicates the actions offered by the data source. It
    /// will be sent immediately after creating the wl_data_offer object,
    /// or anytime the source side changes its offered actions through
    /// wl_data_source.set_actions.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct SourceActions {
        #[allow(clippy::doc_lazy_continuation)]
        /// Actions offered by the data source.
        pub source_actions: ::cosplay_codec::EnumArg<
            crate::wl_data_device_manager::DndAction,
            u32,
        >,
    }
    impl ::cosplay_codec::Message for SourceActions {
        type Interface = WlDataOffer;
        const OP_CODE: u16 = 1u16;
        const NAME: &str = "source_actions";
    }
    impl ::cosplay_codec::EncodeMessage for SourceActions {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.source_actions, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for SourceActions {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                source_actions: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Notify the selected action.
    ///
    /// This event indicates the action selected by the compositor after
    /// matching the source/destination side actions. Only one action (or
    /// none) will be offered here.
    ///
    /// This event can be emitted multiple times during the drag-and-drop
    /// operation in response to destination side action changes through
    /// wl_data_offer.set_actions.
    ///
    /// This event will no longer be emitted after wl_data_device.drop
    /// happened on the drag-and-drop destination, the client must
    /// honor the last action received, or the last preferred one set
    /// through wl_data_offer.set_actions when handling an "ask" action.
    ///
    /// Compositors may also change the selected action on the fly, mainly
    /// in response to keyboard modifier changes during the drag-and-drop
    /// operation.
    ///
    /// The most recent action received is always the valid one. Prior to
    /// receiving wl_data_device.drop, the chosen action may change (e.g.
    /// due to keyboard modifiers being pressed). At the time of receiving
    /// wl_data_device.drop the drag-and-drop destination must honor the
    /// last action received.
    ///
    /// Action changes may still happen after wl_data_device.drop,
    /// especially on "ask" actions, where the drag-and-drop destination
    /// may choose another action afterwards. Action changes happening
    /// at this stage are always the result of inter-client negotiation, the
    /// compositor shall no longer be able to induce a different action.
    ///
    /// Upon "ask" actions, it is expected that the drag-and-drop destination
    /// may potentially choose a different action and/or mime type,
    /// based on wl_data_offer.source_actions and finally chosen by the
    /// user (e.g. popping up a menu with the available options). The
    /// final wl_data_offer.set_actions and wl_data_offer.accept requests
    /// must happen before the call to wl_data_offer.finish.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Action {
        #[allow(clippy::doc_lazy_continuation)]
        /// Action selected by the compositor.
        pub dnd_action: ::cosplay_codec::EnumArg<
            crate::wl_data_device_manager::DndAction,
            u32,
        >,
    }
    impl ::cosplay_codec::Message for Action {
        type Interface = WlDataOffer;
        const OP_CODE: u16 = 2u16;
        const NAME: &str = "action";
    }
    impl ::cosplay_codec::EncodeMessage for Action {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.dnd_action, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for Action {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                dnd_action: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[derive(Debug)]
    pub enum WlDataOfferEvent {
        Offer(Offer),
        SourceActions(SourceActions),
        Action(Action),
    }
    impl ::cosplay_codec::Inbound<::cosplay_codec::Event> for WlDataOffer {
        type Enum = WlDataOfferEvent;
        fn from_opaque(
            message: ::cosplay_codec::OpaqueMessage,
        ) -> Result<Self::Enum, ::cosplay_codec::IntoInboundError> {
            #[allow(clippy::match_single_binding)]
            match message.opcode() {
                <Offer as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlDataOfferEvent::Offer)
                        .map_err(::cosplay_codec::IntoInboundError::from_decode::<Offer>)
                }
                <SourceActions as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlDataOfferEvent::SourceActions)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<
                                SourceActions,
                            >,
                        )
                }
                <Action as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlDataOfferEvent::Action)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<Action>,
                        )
                }
                _ => Err(::cosplay_codec::IntoInboundError::UnknownOpcode(message)),
            }
        }
    }
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum Error {
        #[allow(clippy::doc_lazy_continuation)]
        /// Finish request was called untimely.
        InvalidFinish,
        #[allow(clippy::doc_lazy_continuation)]
        /// Action mask contains invalid values.
        InvalidActionMask,
        #[allow(clippy::doc_lazy_continuation)]
        /// Action argument has an invalid value.
        InvalidAction,
        #[allow(clippy::doc_lazy_continuation)]
        /// Offer doesn't accept this request.
        InvalidOffer,
        /// Fallback variant for undocumented entry values.
        ///
        /// Stored as an i64 to accommodate for both i32 and u32 reprs.
        Other(i64),
    }
    impl ::cosplay_codec::Enumeration<u32> for Error {
        fn from_repr(repr: u32) -> Self {
            #[allow(clippy::match_single_binding)]
            match repr {
                0 => Error::InvalidFinish,
                1 => Error::InvalidActionMask,
                2 => Error::InvalidAction,
                3 => Error::InvalidOffer,
                other => Error::Other(other as i64),
            }
        }
        fn to_repr(&self) -> u32 {
            match self {
                Error::InvalidFinish => 0,
                Error::InvalidActionMask => 1,
                Error::InvalidAction => 2,
                Error::InvalidOffer => 3,
                Error::Other(other) => *other as u32,
            }
        }
    }
    impl ::cosplay_codec::Enumeration<i32> for Error {
        fn from_repr(repr: i32) -> Self {
            #[allow(clippy::match_single_binding)]
            match repr {
                0 => Error::InvalidFinish,
                1 => Error::InvalidActionMask,
                2 => Error::InvalidAction,
                3 => Error::InvalidOffer,
                other => Error::Other(other as i64),
            }
        }
        fn to_repr(&self) -> i32 {
            match self {
                Error::InvalidFinish => 0,
                Error::InvalidActionMask => 1,
                Error::InvalidAction => 2,
                Error::InvalidOffer => 3,
                Error::Other(other) => *other as i32,
            }
        }
    }
}
pub mod wl_data_source {
    #[allow(clippy::doc_lazy_continuation)]
    /// Offer to transfer data.
    ///
    /// The wl_data_source object is the source side of a wl_data_offer.
    /// It is created by the source client in a data transfer and
    /// provides a way to describe the offered data and a way to respond
    /// to requests to transfer the data.
    pub struct WlDataSource;
    impl ::cosplay_codec::Interface for WlDataSource {
        const NAME: &str = "wl_data_source";
        const VERSION: u32 = 4u32;
        const FROZEN: bool = false;
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Add an offered mime type.
    ///
    /// This request adds a mime type to the set of mime types
    /// advertised to targets.  Can be called several times to offer
    /// multiple types.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Offer {
        #[allow(clippy::doc_lazy_continuation)]
        /// Mime type offered by the data source.
        pub mime_type: ::std::string::String,
    }
    impl ::cosplay_codec::Message for Offer {
        type Interface = WlDataSource;
        const OP_CODE: u16 = 0u16;
        const NAME: &str = "offer";
    }
    impl ::cosplay_codec::EncodeMessage for Offer {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.mime_type, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for Offer {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                mime_type: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Destroy the data source.
    ///
    /// Destroy the data source.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Destroy;
    impl ::cosplay_codec::Message for Destroy {
        type Interface = WlDataSource;
        const OP_CODE: u16 = 1u16;
        const NAME: &str = "destroy";
    }
    impl ::cosplay_codec::EncodeMessage for Destroy {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {}
    }
    impl ::cosplay_codec::DecodeMessage for Destroy {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self)
        }
    }
    impl ::cosplay_codec::ReleaseRequest for WlDataSource {
        type Message = Destroy;
        fn message() -> Self::Message {
            Destroy
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Set the available drag-and-drop actions.
    ///
    /// Sets the actions that the source side client supports for this
    /// operation. This request may trigger wl_data_source.action and
    /// wl_data_offer.action events if the compositor needs to change the
    /// selected action.
    ///
    /// The dnd_actions argument must contain only values expressed in the
    /// wl_data_device_manager.dnd_actions enum, otherwise it will result
    /// in a protocol error.
    ///
    /// This request must be made once only, and can only be made on sources
    /// used in drag-and-drop, so it must be performed before
    /// wl_data_device.start_drag. Attempting to use the source other than
    /// for drag-and-drop will raise a protocol error.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct SetActions {
        #[allow(clippy::doc_lazy_continuation)]
        /// Actions supported by the data source.
        pub dnd_actions: ::cosplay_codec::EnumArg<
            crate::wl_data_device_manager::DndAction,
            u32,
        >,
    }
    impl ::cosplay_codec::Message for SetActions {
        type Interface = WlDataSource;
        const OP_CODE: u16 = 2u16;
        const NAME: &str = "set_actions";
    }
    impl ::cosplay_codec::EncodeMessage for SetActions {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.dnd_actions, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for SetActions {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                dnd_actions: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[derive(Debug)]
    pub enum WlDataSourceRequest {
        Offer(Offer),
        Destroy(Destroy),
        SetActions(SetActions),
    }
    impl ::cosplay_codec::Inbound<::cosplay_codec::Request> for WlDataSource {
        type Enum = WlDataSourceRequest;
        fn from_opaque(
            message: ::cosplay_codec::OpaqueMessage,
        ) -> Result<Self::Enum, ::cosplay_codec::IntoInboundError> {
            #[allow(clippy::match_single_binding)]
            match message.opcode() {
                <Offer as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlDataSourceRequest::Offer)
                        .map_err(::cosplay_codec::IntoInboundError::from_decode::<Offer>)
                }
                <Destroy as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlDataSourceRequest::Destroy)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<Destroy>,
                        )
                }
                <SetActions as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlDataSourceRequest::SetActions)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<SetActions>,
                        )
                }
                _ => Err(::cosplay_codec::IntoInboundError::UnknownOpcode(message)),
            }
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// A target accepts an offered mime type.
    ///
    /// Sent when a target accepts pointer_focus or motion events.  If
    /// a target does not accept any of the offered types, type is NULL.
    ///
    /// Used for feedback during drag-and-drop.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Target {
        #[allow(clippy::doc_lazy_continuation)]
        /// Mime type accepted by the target.
        pub mime_type: ::std::option::Option<::std::string::String>,
    }
    impl ::cosplay_codec::Message for Target {
        type Interface = WlDataSource;
        const OP_CODE: u16 = 0u16;
        const NAME: &str = "target";
    }
    impl ::cosplay_codec::EncodeMessage for Target {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.mime_type, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for Target {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                mime_type: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Send the data.
    ///
    /// Request for data from the client.  Send the data as the
    /// specified mime type over the passed file descriptor, then
    /// close it.
    #[derive(Debug)]
    pub struct Send {
        #[allow(clippy::doc_lazy_continuation)]
        /// Mime type for the data.
        pub mime_type: ::std::string::String,
        #[allow(clippy::doc_lazy_continuation)]
        /// File descriptor for the data.
        pub fd: ::std::sync::Arc<::std::os::fd::OwnedFd>,
    }
    impl ::cosplay_codec::Message for Send {
        type Interface = WlDataSource;
        const OP_CODE: u16 = 1u16;
        const NAME: &str = "send";
    }
    impl ::cosplay_codec::EncodeMessage for Send {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.mime_type, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.fd, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for Send {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                mime_type: ::cosplay_codec::ParseArgument::parse(_bag)?,
                fd: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Selection was cancelled.
    ///
    /// This data source is no longer valid. There are several reasons why
    /// this could happen:
    ///
    /// - The data source has been replaced by another data source.
    /// - The drag-and-drop operation was performed, but the drop destination
    /// did not accept any of the mime types offered through
    /// wl_data_source.target.
    /// - The drag-and-drop operation was performed, but the drop destination
    /// did not select any of the actions present in the mask offered through
    /// wl_data_source.action.
    /// - The drag-and-drop operation was performed but didn't happen over a
    /// surface.
    /// - The compositor cancelled the drag-and-drop operation (e.g. compositor
    /// dependent timeouts to avoid stale drag-and-drop transfers).
    ///
    /// The client should clean up and destroy this data source.
    ///
    /// For objects of version 2 or older, wl_data_source.cancelled will
    /// only be emitted if the data source was replaced by another data
    /// source.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Cancelled;
    impl ::cosplay_codec::Message for Cancelled {
        type Interface = WlDataSource;
        const OP_CODE: u16 = 2u16;
        const NAME: &str = "cancelled";
    }
    impl ::cosplay_codec::EncodeMessage for Cancelled {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {}
    }
    impl ::cosplay_codec::DecodeMessage for Cancelled {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self)
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// The drag-and-drop operation physically finished.
    ///
    /// The user performed the drop action. This event does not indicate
    /// acceptance, wl_data_source.cancelled may still be emitted afterwards
    /// if the drop destination does not accept any mime type.
    ///
    /// However, this event might not be received if the compositor cancelled
    /// the drag-and-drop operation before this event could happen.
    ///
    /// Note that the data_source may still be used in the future and should
    /// not be destroyed here.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct DndDropPerformed;
    impl ::cosplay_codec::Message for DndDropPerformed {
        type Interface = WlDataSource;
        const OP_CODE: u16 = 3u16;
        const NAME: &str = "dnd_drop_performed";
    }
    impl ::cosplay_codec::EncodeMessage for DndDropPerformed {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {}
    }
    impl ::cosplay_codec::DecodeMessage for DndDropPerformed {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self)
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// The drag-and-drop operation concluded.
    ///
    /// The drop destination finished interoperating with this data
    /// source, so the client is now free to destroy this data source and
    /// free all associated data.
    ///
    /// If the action used to perform the operation was "move", the
    /// source can now delete the transferred data.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct DndFinished;
    impl ::cosplay_codec::Message for DndFinished {
        type Interface = WlDataSource;
        const OP_CODE: u16 = 4u16;
        const NAME: &str = "dnd_finished";
    }
    impl ::cosplay_codec::EncodeMessage for DndFinished {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {}
    }
    impl ::cosplay_codec::DecodeMessage for DndFinished {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self)
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Notify the selected action.
    ///
    /// This event indicates the action selected by the compositor after
    /// matching the source/destination side actions. Only one action (or
    /// none) will be offered here.
    ///
    /// This event can be emitted multiple times during the drag-and-drop
    /// operation, mainly in response to destination side changes through
    /// wl_data_offer.set_actions, and as the data device enters/leaves
    /// surfaces.
    ///
    /// It is only possible to receive this event after
    /// wl_data_source.dnd_drop_performed if the drag-and-drop operation
    /// ended in an "ask" action, in which case the final wl_data_source.action
    /// event will happen immediately before wl_data_source.dnd_finished.
    ///
    /// Compositors may also change the selected action on the fly, mainly
    /// in response to keyboard modifier changes during the drag-and-drop
    /// operation.
    ///
    /// The most recent action received is always the valid one. The chosen
    /// action may change alongside negotiation (e.g. an "ask" action can turn
    /// into a "move" operation), so the effects of the final action must
    /// always be applied in wl_data_source.dnd_finished.
    ///
    /// Clients can trigger cursor surface changes from this point, so
    /// they reflect the current action.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Action {
        #[allow(clippy::doc_lazy_continuation)]
        /// Action selected by the compositor.
        pub dnd_action: ::cosplay_codec::EnumArg<
            crate::wl_data_device_manager::DndAction,
            u32,
        >,
    }
    impl ::cosplay_codec::Message for Action {
        type Interface = WlDataSource;
        const OP_CODE: u16 = 5u16;
        const NAME: &str = "action";
    }
    impl ::cosplay_codec::EncodeMessage for Action {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.dnd_action, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for Action {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                dnd_action: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[derive(Debug)]
    pub enum WlDataSourceEvent {
        Target(Target),
        Send(Send),
        Cancelled(Cancelled),
        DndDropPerformed(DndDropPerformed),
        DndFinished(DndFinished),
        Action(Action),
    }
    impl ::cosplay_codec::Inbound<::cosplay_codec::Event> for WlDataSource {
        type Enum = WlDataSourceEvent;
        fn from_opaque(
            message: ::cosplay_codec::OpaqueMessage,
        ) -> Result<Self::Enum, ::cosplay_codec::IntoInboundError> {
            #[allow(clippy::match_single_binding)]
            match message.opcode() {
                <Target as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlDataSourceEvent::Target)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<Target>,
                        )
                }
                <Send as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlDataSourceEvent::Send)
                        .map_err(::cosplay_codec::IntoInboundError::from_decode::<Send>)
                }
                <Cancelled as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlDataSourceEvent::Cancelled)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<Cancelled>,
                        )
                }
                <DndDropPerformed as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlDataSourceEvent::DndDropPerformed)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<
                                DndDropPerformed,
                            >,
                        )
                }
                <DndFinished as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlDataSourceEvent::DndFinished)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<DndFinished>,
                        )
                }
                <Action as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlDataSourceEvent::Action)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<Action>,
                        )
                }
                _ => Err(::cosplay_codec::IntoInboundError::UnknownOpcode(message)),
            }
        }
    }
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum Error {
        #[allow(clippy::doc_lazy_continuation)]
        /// Action mask contains invalid values.
        InvalidActionMask,
        #[allow(clippy::doc_lazy_continuation)]
        /// Source doesn't accept this request.
        InvalidSource,
        /// Fallback variant for undocumented entry values.
        ///
        /// Stored as an i64 to accommodate for both i32 and u32 reprs.
        Other(i64),
    }
    impl ::cosplay_codec::Enumeration<u32> for Error {
        fn from_repr(repr: u32) -> Self {
            #[allow(clippy::match_single_binding)]
            match repr {
                0 => Error::InvalidActionMask,
                1 => Error::InvalidSource,
                other => Error::Other(other as i64),
            }
        }
        fn to_repr(&self) -> u32 {
            match self {
                Error::InvalidActionMask => 0,
                Error::InvalidSource => 1,
                Error::Other(other) => *other as u32,
            }
        }
    }
    impl ::cosplay_codec::Enumeration<i32> for Error {
        fn from_repr(repr: i32) -> Self {
            #[allow(clippy::match_single_binding)]
            match repr {
                0 => Error::InvalidActionMask,
                1 => Error::InvalidSource,
                other => Error::Other(other as i64),
            }
        }
        fn to_repr(&self) -> i32 {
            match self {
                Error::InvalidActionMask => 0,
                Error::InvalidSource => 1,
                Error::Other(other) => *other as i32,
            }
        }
    }
}
pub mod wl_data_device {
    #[allow(clippy::doc_lazy_continuation)]
    /// Data transfer device.
    ///
    /// There is one wl_data_device per seat which can be obtained
    /// from the global wl_data_device_manager singleton.
    ///
    /// A wl_data_device provides access to inter-client data transfer
    /// mechanisms such as copy-and-paste and drag-and-drop.
    pub struct WlDataDevice;
    impl ::cosplay_codec::Interface for WlDataDevice {
        const NAME: &str = "wl_data_device";
        const VERSION: u32 = 4u32;
        const FROZEN: bool = false;
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Start drag-and-drop operation.
    ///
    /// This request asks the compositor to start a drag-and-drop
    /// operation on behalf of the client.
    ///
    /// The source argument is the data source that provides the data
    /// for the eventual data transfer. If source is NULL, enter, leave
    /// and motion events are sent only to the client that initiated the
    /// drag and the client is expected to handle the data passing
    /// internally. If source is destroyed, the drag-and-drop session will be
    /// cancelled.
    ///
    /// The origin surface is the surface where the drag originates and
    /// the client must have an active implicit grab that matches the
    /// serial.
    ///
    /// The icon surface is an optional (can be NULL) surface that
    /// provides an icon to be moved around with the cursor.  Initially,
    /// the top-left corner of the icon surface is placed at the cursor
    /// hotspot, but subsequent wl_surface.offset requests can move the
    /// relative position. Attach requests must be confirmed with
    /// wl_surface.commit as usual. The icon surface is given the role of
    /// a drag-and-drop icon. If the icon surface already has another role,
    /// it raises a protocol error.
    ///
    /// The input region is ignored for wl_surfaces with the role of a
    /// drag-and-drop icon.
    ///
    /// The given source may not be used in any further set_selection or
    /// start_drag requests. Attempting to reuse a previously-used source
    /// may send a used_source error.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct StartDrag {
        #[allow(clippy::doc_lazy_continuation)]
        /// Data source for the eventual transfer.
        pub source: ::std::option::Option<
            ::cosplay_codec::ObjectId<crate::wl_data_source::WlDataSource>,
        >,
        #[allow(clippy::doc_lazy_continuation)]
        /// Surface where the drag originates.
        pub origin: ::cosplay_codec::ObjectId<crate::wl_surface::WlSurface>,
        #[allow(clippy::doc_lazy_continuation)]
        /// Drag-and-drop icon surface.
        pub icon: ::std::option::Option<
            ::cosplay_codec::ObjectId<crate::wl_surface::WlSurface>,
        >,
        #[allow(clippy::doc_lazy_continuation)]
        /// Serial number of the implicit grab on the origin.
        pub serial: u32,
    }
    impl ::cosplay_codec::Message for StartDrag {
        type Interface = WlDataDevice;
        const OP_CODE: u16 = 0u16;
        const NAME: &str = "start_drag";
    }
    impl ::cosplay_codec::EncodeMessage for StartDrag {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.source, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.origin, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.icon, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.serial, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for StartDrag {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                source: ::cosplay_codec::ParseArgument::parse(_bag)?,
                origin: ::cosplay_codec::ParseArgument::parse(_bag)?,
                icon: ::cosplay_codec::ParseArgument::parse(_bag)?,
                serial: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Copy data to the selection.
    ///
    /// This request asks the compositor to set the selection
    /// to the data from the source on behalf of the client.
    ///
    /// To unset the selection, set the source to NULL.
    ///
    /// The given source may not be used in any further set_selection or
    /// start_drag requests. Attempting to reuse a previously-used source
    /// may send a used_source error.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct SetSelection {
        #[allow(clippy::doc_lazy_continuation)]
        /// Data source for the selection.
        pub source: ::std::option::Option<
            ::cosplay_codec::ObjectId<crate::wl_data_source::WlDataSource>,
        >,
        #[allow(clippy::doc_lazy_continuation)]
        /// Serial number of the event that triggered this request.
        pub serial: u32,
    }
    impl ::cosplay_codec::Message for SetSelection {
        type Interface = WlDataDevice;
        const OP_CODE: u16 = 1u16;
        const NAME: &str = "set_selection";
    }
    impl ::cosplay_codec::EncodeMessage for SetSelection {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.source, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.serial, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for SetSelection {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                source: ::cosplay_codec::ParseArgument::parse(_bag)?,
                serial: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Destroy data device.
    ///
    /// This request destroys the data device.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Release;
    impl ::cosplay_codec::Message for Release {
        type Interface = WlDataDevice;
        const OP_CODE: u16 = 2u16;
        const NAME: &str = "release";
    }
    impl ::cosplay_codec::EncodeMessage for Release {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {}
    }
    impl ::cosplay_codec::DecodeMessage for Release {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self)
        }
    }
    impl ::cosplay_codec::ReleaseRequest for WlDataDevice {
        type Message = Release;
        fn message() -> Self::Message {
            Release
        }
    }
    #[derive(Debug)]
    pub enum WlDataDeviceRequest {
        StartDrag(StartDrag),
        SetSelection(SetSelection),
        Release(Release),
    }
    impl ::cosplay_codec::Inbound<::cosplay_codec::Request> for WlDataDevice {
        type Enum = WlDataDeviceRequest;
        fn from_opaque(
            message: ::cosplay_codec::OpaqueMessage,
        ) -> Result<Self::Enum, ::cosplay_codec::IntoInboundError> {
            #[allow(clippy::match_single_binding)]
            match message.opcode() {
                <StartDrag as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlDataDeviceRequest::StartDrag)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<StartDrag>,
                        )
                }
                <SetSelection as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlDataDeviceRequest::SetSelection)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<
                                SetSelection,
                            >,
                        )
                }
                <Release as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlDataDeviceRequest::Release)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<Release>,
                        )
                }
                _ => Err(::cosplay_codec::IntoInboundError::UnknownOpcode(message)),
            }
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Introduce a new wl_data_offer.
    ///
    /// The data_offer event introduces a new wl_data_offer object,
    /// which will subsequently be used in either the
    /// data_device.enter event (for drag-and-drop) or the
    /// data_device.selection event (for selections).  Immediately
    /// following the data_device.data_offer event, the new data_offer
    /// object will send out data_offer.offer events to describe the
    /// mime types it offers.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct DataOffer {
        #[allow(clippy::doc_lazy_continuation)]
        /// The new data_offer object.
        pub id: ::cosplay_codec::ObjectId<crate::wl_data_offer::WlDataOffer>,
    }
    impl ::cosplay_codec::Message for DataOffer {
        type Interface = WlDataDevice;
        const OP_CODE: u16 = 0u16;
        const NAME: &str = "data_offer";
    }
    impl ::cosplay_codec::EncodeMessage for DataOffer {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.id, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for DataOffer {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                id: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Initiate drag-and-drop session.
    ///
    /// This event is sent when an active drag-and-drop pointer enters
    /// a surface owned by the client.  The position of the pointer at
    /// enter time is provided by the x and y arguments, in surface-local
    /// coordinates.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Enter {
        #[allow(clippy::doc_lazy_continuation)]
        /// Serial number of the enter event.
        pub serial: u32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Client surface entered.
        pub surface: ::cosplay_codec::ObjectId<crate::wl_surface::WlSurface>,
        #[allow(clippy::doc_lazy_continuation)]
        /// Surface-local x coordinate.
        pub x: ::cosplay_codec::Fixed,
        #[allow(clippy::doc_lazy_continuation)]
        /// Surface-local y coordinate.
        pub y: ::cosplay_codec::Fixed,
        #[allow(clippy::doc_lazy_continuation)]
        /// Source data_offer object.
        pub id: ::std::option::Option<
            ::cosplay_codec::ObjectId<crate::wl_data_offer::WlDataOffer>,
        >,
    }
    impl ::cosplay_codec::Message for Enter {
        type Interface = WlDataDevice;
        const OP_CODE: u16 = 1u16;
        const NAME: &str = "enter";
    }
    impl ::cosplay_codec::EncodeMessage for Enter {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.serial, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.surface, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.x, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.y, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.id, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for Enter {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                serial: ::cosplay_codec::ParseArgument::parse(_bag)?,
                surface: ::cosplay_codec::ParseArgument::parse(_bag)?,
                x: ::cosplay_codec::ParseArgument::parse(_bag)?,
                y: ::cosplay_codec::ParseArgument::parse(_bag)?,
                id: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// End drag-and-drop session.
    ///
    /// This event is sent when the drag-and-drop pointer leaves the
    /// surface and the session ends.  The client must destroy the
    /// wl_data_offer introduced at enter time at this point.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Leave;
    impl ::cosplay_codec::Message for Leave {
        type Interface = WlDataDevice;
        const OP_CODE: u16 = 2u16;
        const NAME: &str = "leave";
    }
    impl ::cosplay_codec::EncodeMessage for Leave {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {}
    }
    impl ::cosplay_codec::DecodeMessage for Leave {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self)
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Drag-and-drop session motion.
    ///
    /// This event is sent when the drag-and-drop pointer moves within
    /// the currently focused surface. The new position of the pointer
    /// is provided by the x and y arguments, in surface-local
    /// coordinates.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Motion {
        #[allow(clippy::doc_lazy_continuation)]
        /// Timestamp with millisecond granularity.
        pub time: u32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Surface-local x coordinate.
        pub x: ::cosplay_codec::Fixed,
        #[allow(clippy::doc_lazy_continuation)]
        /// Surface-local y coordinate.
        pub y: ::cosplay_codec::Fixed,
    }
    impl ::cosplay_codec::Message for Motion {
        type Interface = WlDataDevice;
        const OP_CODE: u16 = 3u16;
        const NAME: &str = "motion";
    }
    impl ::cosplay_codec::EncodeMessage for Motion {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.time, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.x, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.y, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for Motion {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                time: ::cosplay_codec::ParseArgument::parse(_bag)?,
                x: ::cosplay_codec::ParseArgument::parse(_bag)?,
                y: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// End drag-and-drop session successfully.
    ///
    /// The event is sent when a drag-and-drop operation is ended
    /// because the implicit grab is removed.
    ///
    /// The drag-and-drop destination is expected to honor the last action
    /// received through wl_data_offer.action, if the resulting action is
    /// "copy" or "move", the destination can still perform
    /// wl_data_offer.receive requests, and is expected to end all
    /// transfers with a wl_data_offer.finish request.
    ///
    /// If the resulting action is "ask", the action will not be considered
    /// final. The drag-and-drop destination is expected to perform one last
    /// wl_data_offer.set_actions request, or wl_data_offer.destroy in order
    /// to cancel the operation.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Drop;
    impl ::cosplay_codec::Message for Drop {
        type Interface = WlDataDevice;
        const OP_CODE: u16 = 4u16;
        const NAME: &str = "drop";
    }
    impl ::cosplay_codec::EncodeMessage for Drop {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {}
    }
    impl ::cosplay_codec::DecodeMessage for Drop {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self)
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Advertise new selection.
    ///
    /// The selection event is sent out to notify the client of a new
    /// wl_data_offer for the selection for this device.  The
    /// data_device.data_offer and the data_offer.offer events are
    /// sent out immediately before this event to introduce the data
    /// offer object.  The selection event is sent to a client
    /// immediately before receiving keyboard focus and when a new
    /// selection is set while the client has keyboard focus.  The
    /// data_offer is valid until a new data_offer or NULL is received
    /// or until the client loses keyboard focus.  Switching surface with
    /// keyboard focus within the same client doesn't mean a new selection
    /// will be sent.  The client must destroy the previous selection
    /// data_offer, if any, upon receiving this event.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Selection {
        #[allow(clippy::doc_lazy_continuation)]
        /// Selection data_offer object.
        pub id: ::std::option::Option<
            ::cosplay_codec::ObjectId<crate::wl_data_offer::WlDataOffer>,
        >,
    }
    impl ::cosplay_codec::Message for Selection {
        type Interface = WlDataDevice;
        const OP_CODE: u16 = 5u16;
        const NAME: &str = "selection";
    }
    impl ::cosplay_codec::EncodeMessage for Selection {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.id, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for Selection {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                id: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[derive(Debug)]
    pub enum WlDataDeviceEvent {
        DataOffer(DataOffer),
        Enter(Enter),
        Leave(Leave),
        Motion(Motion),
        Drop(Drop),
        Selection(Selection),
    }
    impl ::cosplay_codec::Inbound<::cosplay_codec::Event> for WlDataDevice {
        type Enum = WlDataDeviceEvent;
        fn from_opaque(
            message: ::cosplay_codec::OpaqueMessage,
        ) -> Result<Self::Enum, ::cosplay_codec::IntoInboundError> {
            #[allow(clippy::match_single_binding)]
            match message.opcode() {
                <DataOffer as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlDataDeviceEvent::DataOffer)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<DataOffer>,
                        )
                }
                <Enter as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlDataDeviceEvent::Enter)
                        .map_err(::cosplay_codec::IntoInboundError::from_decode::<Enter>)
                }
                <Leave as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlDataDeviceEvent::Leave)
                        .map_err(::cosplay_codec::IntoInboundError::from_decode::<Leave>)
                }
                <Motion as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlDataDeviceEvent::Motion)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<Motion>,
                        )
                }
                <Drop as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlDataDeviceEvent::Drop)
                        .map_err(::cosplay_codec::IntoInboundError::from_decode::<Drop>)
                }
                <Selection as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlDataDeviceEvent::Selection)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<Selection>,
                        )
                }
                _ => Err(::cosplay_codec::IntoInboundError::UnknownOpcode(message)),
            }
        }
    }
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum Error {
        #[allow(clippy::doc_lazy_continuation)]
        /// Given wl_surface has another role.
        Role,
        #[allow(clippy::doc_lazy_continuation)]
        /// Source has already been used.
        UsedSource,
        /// Fallback variant for undocumented entry values.
        ///
        /// Stored as an i64 to accommodate for both i32 and u32 reprs.
        Other(i64),
    }
    impl ::cosplay_codec::Enumeration<u32> for Error {
        fn from_repr(repr: u32) -> Self {
            #[allow(clippy::match_single_binding)]
            match repr {
                0 => Error::Role,
                1 => Error::UsedSource,
                other => Error::Other(other as i64),
            }
        }
        fn to_repr(&self) -> u32 {
            match self {
                Error::Role => 0,
                Error::UsedSource => 1,
                Error::Other(other) => *other as u32,
            }
        }
    }
    impl ::cosplay_codec::Enumeration<i32> for Error {
        fn from_repr(repr: i32) -> Self {
            #[allow(clippy::match_single_binding)]
            match repr {
                0 => Error::Role,
                1 => Error::UsedSource,
                other => Error::Other(other as i64),
            }
        }
        fn to_repr(&self) -> i32 {
            match self {
                Error::Role => 0,
                Error::UsedSource => 1,
                Error::Other(other) => *other as i32,
            }
        }
    }
}
pub mod wl_data_device_manager {
    #[allow(clippy::doc_lazy_continuation)]
    /// Data transfer interface.
    ///
    /// The wl_data_device_manager is a singleton global object that
    /// provides access to inter-client data transfer mechanisms such as
    /// copy-and-paste and drag-and-drop.  These mechanisms are tied to
    /// a wl_seat and this interface lets a client get a wl_data_device
    /// corresponding to a wl_seat.
    ///
    /// Depending on the version bound, the objects created from the bound
    /// wl_data_device_manager object will have different requirements for
    /// functioning properly. See wl_data_source.set_actions,
    /// wl_data_offer.accept and wl_data_offer.finish for details.
    pub struct WlDataDeviceManager;
    impl ::cosplay_codec::Interface for WlDataDeviceManager {
        const NAME: &str = "wl_data_device_manager";
        const VERSION: u32 = 4u32;
        const FROZEN: bool = false;
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Create a new data source.
    ///
    /// Create a new data source.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct CreateDataSource {
        #[allow(clippy::doc_lazy_continuation)]
        /// Data source to create.
        pub id: ::cosplay_codec::ObjectId<crate::wl_data_source::WlDataSource>,
    }
    impl ::cosplay_codec::Message for CreateDataSource {
        type Interface = WlDataDeviceManager;
        const OP_CODE: u16 = 0u16;
        const NAME: &str = "create_data_source";
    }
    impl ::cosplay_codec::EncodeMessage for CreateDataSource {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.id, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for CreateDataSource {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                id: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Create a new data device.
    ///
    /// Create a new data device for a given seat.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct GetDataDevice {
        #[allow(clippy::doc_lazy_continuation)]
        /// Data device to create.
        pub id: ::cosplay_codec::ObjectId<crate::wl_data_device::WlDataDevice>,
        #[allow(clippy::doc_lazy_continuation)]
        /// Seat associated with the data device.
        pub seat: ::cosplay_codec::ObjectId<crate::wl_seat::WlSeat>,
    }
    impl ::cosplay_codec::Message for GetDataDevice {
        type Interface = WlDataDeviceManager;
        const OP_CODE: u16 = 1u16;
        const NAME: &str = "get_data_device";
    }
    impl ::cosplay_codec::EncodeMessage for GetDataDevice {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.id, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.seat, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for GetDataDevice {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                id: ::cosplay_codec::ParseArgument::parse(_bag)?,
                seat: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Destroy wl_data_device_manager.
    ///
    /// This request destroys the wl_data_device_manager. This has no effect on any other
    /// objects.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Release;
    impl ::cosplay_codec::Message for Release {
        type Interface = WlDataDeviceManager;
        const OP_CODE: u16 = 2u16;
        const NAME: &str = "release";
    }
    impl ::cosplay_codec::EncodeMessage for Release {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {}
    }
    impl ::cosplay_codec::DecodeMessage for Release {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self)
        }
    }
    impl ::cosplay_codec::ReleaseRequest for WlDataDeviceManager {
        type Message = Release;
        fn message() -> Self::Message {
            Release
        }
    }
    #[derive(Debug)]
    pub enum WlDataDeviceManagerRequest {
        CreateDataSource(CreateDataSource),
        GetDataDevice(GetDataDevice),
        Release(Release),
    }
    impl ::cosplay_codec::Inbound<::cosplay_codec::Request> for WlDataDeviceManager {
        type Enum = WlDataDeviceManagerRequest;
        fn from_opaque(
            message: ::cosplay_codec::OpaqueMessage,
        ) -> Result<Self::Enum, ::cosplay_codec::IntoInboundError> {
            #[allow(clippy::match_single_binding)]
            match message.opcode() {
                <CreateDataSource as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlDataDeviceManagerRequest::CreateDataSource)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<
                                CreateDataSource,
                            >,
                        )
                }
                <GetDataDevice as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlDataDeviceManagerRequest::GetDataDevice)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<
                                GetDataDevice,
                            >,
                        )
                }
                <Release as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlDataDeviceManagerRequest::Release)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<Release>,
                        )
                }
                _ => Err(::cosplay_codec::IntoInboundError::UnknownOpcode(message)),
            }
        }
    }
    #[derive(Debug)]
    pub enum WlDataDeviceManagerEvent {}
    impl ::cosplay_codec::Inbound<::cosplay_codec::Event> for WlDataDeviceManager {
        type Enum = WlDataDeviceManagerEvent;
        fn from_opaque(
            message: ::cosplay_codec::OpaqueMessage,
        ) -> Result<Self::Enum, ::cosplay_codec::IntoInboundError> {
            #[allow(clippy::match_single_binding)]
            match message.opcode() {
                _ => Err(::cosplay_codec::IntoInboundError::UnknownOpcode(message)),
            }
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Drag and drop actions.
    ///
    /// This is a bitmask of the available/preferred actions in a
    /// drag-and-drop operation.
    ///
    /// In the compositor, the selected action is a result of matching the
    /// actions offered by the source and destination sides.  "action" events
    /// with a "none" action will be sent to both source and destination if
    /// there is no match. All further checks will effectively happen on
    /// (source actions ∩ destination actions).
    ///
    /// In addition, compositors may also pick different actions in
    /// reaction to key modifiers being pressed. One common design that
    /// is used in major toolkits (and the behavior recommended for
    /// compositors) is:
    ///
    /// - If no modifiers are pressed, the first match (in bit order)
    /// will be used.
    /// - Pressing Shift selects "move", if enabled in the mask.
    /// - Pressing Control selects "copy", if enabled in the mask.
    ///
    /// Behavior beyond that is considered implementation-dependent.
    /// Compositors may for example bind other modifiers (like Alt/Meta)
    /// or drags initiated with other buttons than BTN_LEFT to specific
    /// actions (e.g. "ask").
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct DndAction(u32);
    impl DndAction {
        #[allow(clippy::doc_lazy_continuation)]
        /// No action.
        pub const NONE: DndAction = DndAction(0);
        #[allow(clippy::doc_lazy_continuation)]
        /// Copy action.
        pub const COPY: DndAction = DndAction(1);
        #[allow(clippy::doc_lazy_continuation)]
        /// Move action.
        pub const MOVE: DndAction = DndAction(2);
        #[allow(clippy::doc_lazy_continuation)]
        /// Ask action.
        pub const ASK: DndAction = DndAction(4);
        /// Create an empty instance with its internal value set to zero.
        pub const fn empty() -> Self {
            DndAction(0)
        }
        /// Get the internal bitfield value.
        pub const fn bits(&self) -> u32 {
            self.0
        }
        pub const fn contains(&self, other: Self) -> bool {
            (self.0 & other.0) == other.0
        }
    }
    impl ::std::ops::BitOr for DndAction {
        type Output = Self;
        fn bitor(self, rhs: Self) -> Self {
            DndAction(self.0 | rhs.0)
        }
    }
    impl ::std::ops::BitAnd for DndAction {
        type Output = Self;
        fn bitand(self, rhs: Self) -> Self {
            DndAction(self.0 & rhs.0)
        }
    }
    impl ::std::ops::Sub for DndAction {
        type Output = Self;
        fn sub(self, rhs: Self) -> Self {
            DndAction(self.0 & !rhs.0)
        }
    }
    impl ::cosplay_codec::Enumeration<u32> for DndAction {
        fn from_repr(repr: u32) -> Self {
            Self(repr)
        }
        fn to_repr(&self) -> u32 {
            self.0
        }
    }
}
pub mod wl_shell {
    #[allow(clippy::doc_lazy_continuation)]
    /// Create desktop-style surfaces.
    ///
    /// This interface is implemented by servers that provide
    /// desktop-style user interfaces.
    ///
    /// It allows clients to associate a wl_shell_surface with
    /// a basic surface.
    ///
    /// Note! This protocol is deprecated and not intended for production use.
    /// For desktop-style user interfaces, use xdg_shell. Compositors and clients
    /// should not implement this interface.
    pub struct WlShell;
    impl ::cosplay_codec::Interface for WlShell {
        const NAME: &str = "wl_shell";
        const VERSION: u32 = 1u32;
        const FROZEN: bool = false;
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Create a shell surface from a surface.
    ///
    /// Create a shell surface for an existing surface. This gives
    /// the wl_surface the role of a shell surface. If the wl_surface
    /// already has another role, it raises a protocol error.
    ///
    /// Only one shell surface can be associated with a given surface.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct GetShellSurface {
        #[allow(clippy::doc_lazy_continuation)]
        /// Shell surface to create.
        pub id: ::cosplay_codec::ObjectId<crate::wl_shell_surface::WlShellSurface>,
        #[allow(clippy::doc_lazy_continuation)]
        /// Surface to be given the shell surface role.
        pub surface: ::cosplay_codec::ObjectId<crate::wl_surface::WlSurface>,
    }
    impl ::cosplay_codec::Message for GetShellSurface {
        type Interface = WlShell;
        const OP_CODE: u16 = 0u16;
        const NAME: &str = "get_shell_surface";
    }
    impl ::cosplay_codec::EncodeMessage for GetShellSurface {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.id, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.surface, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for GetShellSurface {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                id: ::cosplay_codec::ParseArgument::parse(_bag)?,
                surface: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[derive(Debug)]
    pub enum WlShellRequest {
        GetShellSurface(GetShellSurface),
    }
    impl ::cosplay_codec::Inbound<::cosplay_codec::Request> for WlShell {
        type Enum = WlShellRequest;
        fn from_opaque(
            message: ::cosplay_codec::OpaqueMessage,
        ) -> Result<Self::Enum, ::cosplay_codec::IntoInboundError> {
            #[allow(clippy::match_single_binding)]
            match message.opcode() {
                <GetShellSurface as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlShellRequest::GetShellSurface)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<
                                GetShellSurface,
                            >,
                        )
                }
                _ => Err(::cosplay_codec::IntoInboundError::UnknownOpcode(message)),
            }
        }
    }
    #[derive(Debug)]
    pub enum WlShellEvent {}
    impl ::cosplay_codec::Inbound<::cosplay_codec::Event> for WlShell {
        type Enum = WlShellEvent;
        fn from_opaque(
            message: ::cosplay_codec::OpaqueMessage,
        ) -> Result<Self::Enum, ::cosplay_codec::IntoInboundError> {
            #[allow(clippy::match_single_binding)]
            match message.opcode() {
                _ => Err(::cosplay_codec::IntoInboundError::UnknownOpcode(message)),
            }
        }
    }
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum Error {
        #[allow(clippy::doc_lazy_continuation)]
        /// Given wl_surface has another role.
        Role,
        /// Fallback variant for undocumented entry values.
        ///
        /// Stored as an i64 to accommodate for both i32 and u32 reprs.
        Other(i64),
    }
    impl ::cosplay_codec::Enumeration<u32> for Error {
        fn from_repr(repr: u32) -> Self {
            #[allow(clippy::match_single_binding)]
            match repr {
                0 => Error::Role,
                other => Error::Other(other as i64),
            }
        }
        fn to_repr(&self) -> u32 {
            match self {
                Error::Role => 0,
                Error::Other(other) => *other as u32,
            }
        }
    }
    impl ::cosplay_codec::Enumeration<i32> for Error {
        fn from_repr(repr: i32) -> Self {
            #[allow(clippy::match_single_binding)]
            match repr {
                0 => Error::Role,
                other => Error::Other(other as i64),
            }
        }
        fn to_repr(&self) -> i32 {
            match self {
                Error::Role => 0,
                Error::Other(other) => *other as i32,
            }
        }
    }
}
pub mod wl_shell_surface {
    #[allow(clippy::doc_lazy_continuation)]
    /// Desktop-style metadata interface.
    ///
    /// An interface that may be implemented by a wl_surface, for
    /// implementations that provide a desktop-style user interface.
    ///
    /// It provides requests to treat surfaces like toplevel, fullscreen
    /// or popup windows, move, resize or maximize them, associate
    /// metadata like title and class, etc.
    ///
    /// On the server side the object is automatically destroyed when
    /// the related wl_surface is destroyed. On the client side,
    /// wl_shell_surface_destroy() must be called before destroying
    /// the wl_surface object.
    pub struct WlShellSurface;
    impl ::cosplay_codec::Interface for WlShellSurface {
        const NAME: &str = "wl_shell_surface";
        const VERSION: u32 = 1u32;
        const FROZEN: bool = false;
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Respond to a ping event.
    ///
    /// A client must respond to a ping event with a pong request or
    /// the client may be deemed unresponsive.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Pong {
        #[allow(clippy::doc_lazy_continuation)]
        /// Serial number of the ping event.
        pub serial: u32,
    }
    impl ::cosplay_codec::Message for Pong {
        type Interface = WlShellSurface;
        const OP_CODE: u16 = 0u16;
        const NAME: &str = "pong";
    }
    impl ::cosplay_codec::EncodeMessage for Pong {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.serial, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for Pong {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                serial: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Start an interactive move.
    ///
    /// Start a pointer-driven move of the surface.
    ///
    /// This request must be used in response to a button press event.
    /// The server may ignore move requests depending on the state of
    /// the surface (e.g. fullscreen or maximized).
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Move {
        #[allow(clippy::doc_lazy_continuation)]
        /// Seat whose pointer is used.
        pub seat: ::cosplay_codec::ObjectId<crate::wl_seat::WlSeat>,
        #[allow(clippy::doc_lazy_continuation)]
        /// Serial number of the implicit grab on the pointer.
        pub serial: u32,
    }
    impl ::cosplay_codec::Message for Move {
        type Interface = WlShellSurface;
        const OP_CODE: u16 = 1u16;
        const NAME: &str = "move";
    }
    impl ::cosplay_codec::EncodeMessage for Move {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.seat, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.serial, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for Move {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                seat: ::cosplay_codec::ParseArgument::parse(_bag)?,
                serial: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Start an interactive resize.
    ///
    /// Start a pointer-driven resizing of the surface.
    ///
    /// This request must be used in response to a button press event.
    /// The server may ignore resize requests depending on the state of
    /// the surface (e.g. fullscreen or maximized).
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Resize {
        #[allow(clippy::doc_lazy_continuation)]
        /// Seat whose pointer is used.
        pub seat: ::cosplay_codec::ObjectId<crate::wl_seat::WlSeat>,
        #[allow(clippy::doc_lazy_continuation)]
        /// Serial number of the implicit grab on the pointer.
        pub serial: u32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Which edge or corner is being dragged.
        pub edges: ::cosplay_codec::EnumArg<ResizeEdge, u32>,
    }
    impl ::cosplay_codec::Message for Resize {
        type Interface = WlShellSurface;
        const OP_CODE: u16 = 2u16;
        const NAME: &str = "resize";
    }
    impl ::cosplay_codec::EncodeMessage for Resize {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.seat, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.serial, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.edges, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for Resize {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                seat: ::cosplay_codec::ParseArgument::parse(_bag)?,
                serial: ::cosplay_codec::ParseArgument::parse(_bag)?,
                edges: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Make the surface a toplevel surface.
    ///
    /// Map the surface as a toplevel surface.
    ///
    /// A toplevel surface is not fullscreen, maximized or transient.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct SetToplevel;
    impl ::cosplay_codec::Message for SetToplevel {
        type Interface = WlShellSurface;
        const OP_CODE: u16 = 3u16;
        const NAME: &str = "set_toplevel";
    }
    impl ::cosplay_codec::EncodeMessage for SetToplevel {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {}
    }
    impl ::cosplay_codec::DecodeMessage for SetToplevel {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self)
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Make the surface a transient surface.
    ///
    /// Map the surface relative to an existing surface.
    ///
    /// The x and y arguments specify the location of the upper left
    /// corner of the surface relative to the upper left corner of the
    /// parent surface, in surface-local coordinates.
    ///
    /// The flags argument controls details of the transient behaviour.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct SetTransient {
        #[allow(clippy::doc_lazy_continuation)]
        /// Parent surface.
        pub parent: ::cosplay_codec::ObjectId<crate::wl_surface::WlSurface>,
        #[allow(clippy::doc_lazy_continuation)]
        /// Surface-local x coordinate.
        pub x: i32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Surface-local y coordinate.
        pub y: i32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Transient surface behavior.
        pub flags: ::cosplay_codec::EnumArg<Transient, u32>,
    }
    impl ::cosplay_codec::Message for SetTransient {
        type Interface = WlShellSurface;
        const OP_CODE: u16 = 4u16;
        const NAME: &str = "set_transient";
    }
    impl ::cosplay_codec::EncodeMessage for SetTransient {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.parent, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.x, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.y, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.flags, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for SetTransient {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                parent: ::cosplay_codec::ParseArgument::parse(_bag)?,
                x: ::cosplay_codec::ParseArgument::parse(_bag)?,
                y: ::cosplay_codec::ParseArgument::parse(_bag)?,
                flags: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Make the surface a fullscreen surface.
    ///
    /// Map the surface as a fullscreen surface.
    ///
    /// If an output parameter is given then the surface will be made
    /// fullscreen on that output. If the client does not specify the
    /// output then the compositor will apply its policy - usually
    /// choosing the output on which the surface has the biggest surface
    /// area.
    ///
    /// The client may specify a method to resolve a size conflict
    /// between the output size and the surface size - this is provided
    /// through the method parameter.
    ///
    /// The framerate parameter is used only when the method is set
    /// to "driver", to indicate the preferred framerate. A value of 0
    /// indicates that the client does not care about framerate.  The
    /// framerate is specified in mHz, that is framerate of 60000 is 60Hz.
    ///
    /// A method of "scale" or "driver" implies a scaling operation of
    /// the surface, either via a direct scaling operation or a change of
    /// the output mode. This will override any kind of output scaling, so
    /// that mapping a surface with a buffer size equal to the mode can
    /// fill the screen independent of buffer_scale.
    ///
    /// A method of "fill" means we don't scale up the buffer, however
    /// any output scale is applied. This means that you may run into
    /// an edge case where the application maps a buffer with the same
    /// size of the output mode but buffer_scale 1 (thus making a
    /// surface larger than the output). In this case it is allowed to
    /// downscale the results to fit the screen.
    ///
    /// The compositor must reply to this request with a configure event
    /// with the dimensions for the output on which the surface will
    /// be made fullscreen.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct SetFullscreen {
        #[allow(clippy::doc_lazy_continuation)]
        /// Method for resolving size conflict.
        pub method: ::cosplay_codec::EnumArg<FullscreenMethod, u32>,
        #[allow(clippy::doc_lazy_continuation)]
        /// Framerate in mHz.
        pub framerate: u32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Output on which the surface is to be fullscreen.
        pub output: ::std::option::Option<
            ::cosplay_codec::ObjectId<crate::wl_output::WlOutput>,
        >,
    }
    impl ::cosplay_codec::Message for SetFullscreen {
        type Interface = WlShellSurface;
        const OP_CODE: u16 = 5u16;
        const NAME: &str = "set_fullscreen";
    }
    impl ::cosplay_codec::EncodeMessage for SetFullscreen {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.method, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.framerate, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.output, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for SetFullscreen {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                method: ::cosplay_codec::ParseArgument::parse(_bag)?,
                framerate: ::cosplay_codec::ParseArgument::parse(_bag)?,
                output: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Make the surface a popup surface.
    ///
    /// Map the surface as a popup.
    ///
    /// A popup surface is a transient surface with an added pointer
    /// grab.
    ///
    /// An existing implicit grab will be changed to owner-events mode,
    /// and the popup grab will continue after the implicit grab ends
    /// (i.e. releasing the mouse button does not cause the popup to
    /// be unmapped).
    ///
    /// The popup grab continues until the window is destroyed or a
    /// mouse button is pressed in any other client's window. A click
    /// in any of the client's surfaces is reported as normal, however,
    /// clicks in other clients' surfaces will be discarded and trigger
    /// the callback.
    ///
    /// The x and y arguments specify the location of the upper left
    /// corner of the surface relative to the upper left corner of the
    /// parent surface, in surface-local coordinates.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct SetPopup {
        #[allow(clippy::doc_lazy_continuation)]
        /// Seat whose pointer is used.
        pub seat: ::cosplay_codec::ObjectId<crate::wl_seat::WlSeat>,
        #[allow(clippy::doc_lazy_continuation)]
        /// Serial number of the implicit grab on the pointer.
        pub serial: u32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Parent surface.
        pub parent: ::cosplay_codec::ObjectId<crate::wl_surface::WlSurface>,
        #[allow(clippy::doc_lazy_continuation)]
        /// Surface-local x coordinate.
        pub x: i32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Surface-local y coordinate.
        pub y: i32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Transient surface behavior.
        pub flags: ::cosplay_codec::EnumArg<Transient, u32>,
    }
    impl ::cosplay_codec::Message for SetPopup {
        type Interface = WlShellSurface;
        const OP_CODE: u16 = 6u16;
        const NAME: &str = "set_popup";
    }
    impl ::cosplay_codec::EncodeMessage for SetPopup {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.seat, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.serial, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.parent, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.x, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.y, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.flags, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for SetPopup {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                seat: ::cosplay_codec::ParseArgument::parse(_bag)?,
                serial: ::cosplay_codec::ParseArgument::parse(_bag)?,
                parent: ::cosplay_codec::ParseArgument::parse(_bag)?,
                x: ::cosplay_codec::ParseArgument::parse(_bag)?,
                y: ::cosplay_codec::ParseArgument::parse(_bag)?,
                flags: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Make the surface a maximized surface.
    ///
    /// Map the surface as a maximized surface.
    ///
    /// If an output parameter is given then the surface will be
    /// maximized on that output. If the client does not specify the
    /// output then the compositor will apply its policy - usually
    /// choosing the output on which the surface has the biggest surface
    /// area.
    ///
    /// The compositor will reply with a configure event telling
    /// the expected new surface size. The operation is completed
    /// on the next buffer attach to this surface.
    ///
    /// A maximized surface typically fills the entire output it is
    /// bound to, except for desktop elements such as panels. This is
    /// the main difference between a maximized shell surface and a
    /// fullscreen shell surface.
    ///
    /// The details depend on the compositor implementation.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct SetMaximized {
        #[allow(clippy::doc_lazy_continuation)]
        /// Output on which the surface is to be maximized.
        pub output: ::std::option::Option<
            ::cosplay_codec::ObjectId<crate::wl_output::WlOutput>,
        >,
    }
    impl ::cosplay_codec::Message for SetMaximized {
        type Interface = WlShellSurface;
        const OP_CODE: u16 = 7u16;
        const NAME: &str = "set_maximized";
    }
    impl ::cosplay_codec::EncodeMessage for SetMaximized {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.output, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for SetMaximized {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                output: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Set surface title.
    ///
    /// Set a short title for the surface.
    ///
    /// This string may be used to identify the surface in a task bar,
    /// window list, or other user interface elements provided by the
    /// compositor.
    ///
    /// The string must be encoded in UTF-8.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct SetTitle {
        #[allow(clippy::doc_lazy_continuation)]
        /// Surface title.
        pub title: ::std::string::String,
    }
    impl ::cosplay_codec::Message for SetTitle {
        type Interface = WlShellSurface;
        const OP_CODE: u16 = 8u16;
        const NAME: &str = "set_title";
    }
    impl ::cosplay_codec::EncodeMessage for SetTitle {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.title, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for SetTitle {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                title: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Set surface class.
    ///
    /// Set a class for the surface.
    ///
    /// The surface class identifies the general class of applications
    /// to which the surface belongs. A common convention is to use the
    /// file name (or the full path if it is a non-standard location) of
    /// the application's .desktop file as the class.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct SetClass {
        #[allow(clippy::doc_lazy_continuation)]
        /// Surface class.
        pub class: ::std::string::String,
    }
    impl ::cosplay_codec::Message for SetClass {
        type Interface = WlShellSurface;
        const OP_CODE: u16 = 9u16;
        const NAME: &str = "set_class";
    }
    impl ::cosplay_codec::EncodeMessage for SetClass {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.class, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for SetClass {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                class: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[derive(Debug)]
    pub enum WlShellSurfaceRequest {
        Pong(Pong),
        Move(Move),
        Resize(Resize),
        SetToplevel(SetToplevel),
        SetTransient(SetTransient),
        SetFullscreen(SetFullscreen),
        SetPopup(SetPopup),
        SetMaximized(SetMaximized),
        SetTitle(SetTitle),
        SetClass(SetClass),
    }
    impl ::cosplay_codec::Inbound<::cosplay_codec::Request> for WlShellSurface {
        type Enum = WlShellSurfaceRequest;
        fn from_opaque(
            message: ::cosplay_codec::OpaqueMessage,
        ) -> Result<Self::Enum, ::cosplay_codec::IntoInboundError> {
            #[allow(clippy::match_single_binding)]
            match message.opcode() {
                <Pong as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlShellSurfaceRequest::Pong)
                        .map_err(::cosplay_codec::IntoInboundError::from_decode::<Pong>)
                }
                <Move as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlShellSurfaceRequest::Move)
                        .map_err(::cosplay_codec::IntoInboundError::from_decode::<Move>)
                }
                <Resize as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlShellSurfaceRequest::Resize)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<Resize>,
                        )
                }
                <SetToplevel as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlShellSurfaceRequest::SetToplevel)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<SetToplevel>,
                        )
                }
                <SetTransient as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlShellSurfaceRequest::SetTransient)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<
                                SetTransient,
                            >,
                        )
                }
                <SetFullscreen as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlShellSurfaceRequest::SetFullscreen)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<
                                SetFullscreen,
                            >,
                        )
                }
                <SetPopup as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlShellSurfaceRequest::SetPopup)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<SetPopup>,
                        )
                }
                <SetMaximized as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlShellSurfaceRequest::SetMaximized)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<
                                SetMaximized,
                            >,
                        )
                }
                <SetTitle as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlShellSurfaceRequest::SetTitle)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<SetTitle>,
                        )
                }
                <SetClass as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlShellSurfaceRequest::SetClass)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<SetClass>,
                        )
                }
                _ => Err(::cosplay_codec::IntoInboundError::UnknownOpcode(message)),
            }
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Ping client.
    ///
    /// Ping a client to check if it is receiving events and sending
    /// requests. A client is expected to reply with a pong request.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Ping {
        #[allow(clippy::doc_lazy_continuation)]
        /// Serial number of the ping.
        pub serial: u32,
    }
    impl ::cosplay_codec::Message for Ping {
        type Interface = WlShellSurface;
        const OP_CODE: u16 = 0u16;
        const NAME: &str = "ping";
    }
    impl ::cosplay_codec::EncodeMessage for Ping {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.serial, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for Ping {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                serial: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Suggest resize.
    ///
    /// The configure event asks the client to resize its surface.
    ///
    /// The size is a hint, in the sense that the client is free to
    /// ignore it if it doesn't resize, pick a smaller size (to
    /// satisfy aspect ratio or resize in steps of NxM pixels).
    ///
    /// The edges parameter provides a hint about how the surface
    /// was resized. The client may use this information to decide
    /// how to adjust its content to the new size (e.g. a scrolling
    /// area might adjust its content position to leave the viewable
    /// content unmoved).
    ///
    /// The client is free to dismiss all but the last configure
    /// event it received.
    ///
    /// The width and height arguments specify the size of the window
    /// in surface-local coordinates.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Configure {
        #[allow(clippy::doc_lazy_continuation)]
        /// How the surface was resized.
        pub edges: ::cosplay_codec::EnumArg<ResizeEdge, u32>,
        #[allow(clippy::doc_lazy_continuation)]
        /// New width of the surface.
        pub width: i32,
        #[allow(clippy::doc_lazy_continuation)]
        /// New height of the surface.
        pub height: i32,
    }
    impl ::cosplay_codec::Message for Configure {
        type Interface = WlShellSurface;
        const OP_CODE: u16 = 1u16;
        const NAME: &str = "configure";
    }
    impl ::cosplay_codec::EncodeMessage for Configure {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.edges, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.width, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.height, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for Configure {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                edges: ::cosplay_codec::ParseArgument::parse(_bag)?,
                width: ::cosplay_codec::ParseArgument::parse(_bag)?,
                height: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Popup interaction is done.
    ///
    /// The popup_done event is sent out when a popup grab is broken,
    /// that is, when the user clicks a surface that doesn't belong
    /// to the client owning the popup surface.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct PopupDone;
    impl ::cosplay_codec::Message for PopupDone {
        type Interface = WlShellSurface;
        const OP_CODE: u16 = 2u16;
        const NAME: &str = "popup_done";
    }
    impl ::cosplay_codec::EncodeMessage for PopupDone {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {}
    }
    impl ::cosplay_codec::DecodeMessage for PopupDone {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self)
        }
    }
    #[derive(Debug)]
    pub enum WlShellSurfaceEvent {
        Ping(Ping),
        Configure(Configure),
        PopupDone(PopupDone),
    }
    impl ::cosplay_codec::Inbound<::cosplay_codec::Event> for WlShellSurface {
        type Enum = WlShellSurfaceEvent;
        fn from_opaque(
            message: ::cosplay_codec::OpaqueMessage,
        ) -> Result<Self::Enum, ::cosplay_codec::IntoInboundError> {
            #[allow(clippy::match_single_binding)]
            match message.opcode() {
                <Ping as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlShellSurfaceEvent::Ping)
                        .map_err(::cosplay_codec::IntoInboundError::from_decode::<Ping>)
                }
                <Configure as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlShellSurfaceEvent::Configure)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<Configure>,
                        )
                }
                <PopupDone as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlShellSurfaceEvent::PopupDone)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<PopupDone>,
                        )
                }
                _ => Err(::cosplay_codec::IntoInboundError::UnknownOpcode(message)),
            }
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Edge values for resizing.
    ///
    /// These values are used to indicate which edge of a surface
    /// is being dragged in a resize operation. The server may
    /// use this information to adapt its behavior, e.g. choose
    /// an appropriate cursor image.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct ResizeEdge(u32);
    impl ResizeEdge {
        #[allow(clippy::doc_lazy_continuation)]
        /// No edge.
        pub const NONE: ResizeEdge = ResizeEdge(0);
        #[allow(clippy::doc_lazy_continuation)]
        /// Top edge.
        pub const TOP: ResizeEdge = ResizeEdge(1);
        #[allow(clippy::doc_lazy_continuation)]
        /// Bottom edge.
        pub const BOTTOM: ResizeEdge = ResizeEdge(2);
        #[allow(clippy::doc_lazy_continuation)]
        /// Left edge.
        pub const LEFT: ResizeEdge = ResizeEdge(4);
        #[allow(clippy::doc_lazy_continuation)]
        /// Top and left edges.
        pub const TOP_LEFT: ResizeEdge = ResizeEdge(5);
        #[allow(clippy::doc_lazy_continuation)]
        /// Bottom and left edges.
        pub const BOTTOM_LEFT: ResizeEdge = ResizeEdge(6);
        #[allow(clippy::doc_lazy_continuation)]
        /// Right edge.
        pub const RIGHT: ResizeEdge = ResizeEdge(8);
        #[allow(clippy::doc_lazy_continuation)]
        /// Top and right edges.
        pub const TOP_RIGHT: ResizeEdge = ResizeEdge(9);
        #[allow(clippy::doc_lazy_continuation)]
        /// Bottom and right edges.
        pub const BOTTOM_RIGHT: ResizeEdge = ResizeEdge(10);
        /// Create an empty instance with its internal value set to zero.
        pub const fn empty() -> Self {
            ResizeEdge(0)
        }
        /// Get the internal bitfield value.
        pub const fn bits(&self) -> u32 {
            self.0
        }
        pub const fn contains(&self, other: Self) -> bool {
            (self.0 & other.0) == other.0
        }
    }
    impl ::std::ops::BitOr for ResizeEdge {
        type Output = Self;
        fn bitor(self, rhs: Self) -> Self {
            ResizeEdge(self.0 | rhs.0)
        }
    }
    impl ::std::ops::BitAnd for ResizeEdge {
        type Output = Self;
        fn bitand(self, rhs: Self) -> Self {
            ResizeEdge(self.0 & rhs.0)
        }
    }
    impl ::std::ops::Sub for ResizeEdge {
        type Output = Self;
        fn sub(self, rhs: Self) -> Self {
            ResizeEdge(self.0 & !rhs.0)
        }
    }
    impl ::cosplay_codec::Enumeration<u32> for ResizeEdge {
        fn from_repr(repr: u32) -> Self {
            Self(repr)
        }
        fn to_repr(&self) -> u32 {
            self.0
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Details of transient behaviour.
    ///
    /// These flags specify details of the expected behaviour
    /// of transient surfaces. Used in the set_transient request.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct Transient(u32);
    impl Transient {
        #[allow(clippy::doc_lazy_continuation)]
        /// Do not set keyboard focus.
        pub const INACTIVE: Transient = Transient(1);
        /// Create an empty instance with its internal value set to zero.
        pub const fn empty() -> Self {
            Transient(0)
        }
        /// Get the internal bitfield value.
        pub const fn bits(&self) -> u32 {
            self.0
        }
        pub const fn contains(&self, other: Self) -> bool {
            (self.0 & other.0) == other.0
        }
    }
    impl ::std::ops::BitOr for Transient {
        type Output = Self;
        fn bitor(self, rhs: Self) -> Self {
            Transient(self.0 | rhs.0)
        }
    }
    impl ::std::ops::BitAnd for Transient {
        type Output = Self;
        fn bitand(self, rhs: Self) -> Self {
            Transient(self.0 & rhs.0)
        }
    }
    impl ::std::ops::Sub for Transient {
        type Output = Self;
        fn sub(self, rhs: Self) -> Self {
            Transient(self.0 & !rhs.0)
        }
    }
    impl ::cosplay_codec::Enumeration<u32> for Transient {
        fn from_repr(repr: u32) -> Self {
            Self(repr)
        }
        fn to_repr(&self) -> u32 {
            self.0
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Different method to set the surface fullscreen.
    ///
    /// Hints to indicate to the compositor how to deal with a conflict
    /// between the dimensions of the surface and the dimensions of the
    /// output. The compositor is free to ignore this parameter.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum FullscreenMethod {
        #[allow(clippy::doc_lazy_continuation)]
        /// No preference, apply default policy.
        Default,
        #[allow(clippy::doc_lazy_continuation)]
        /// Scale, preserve the surface's aspect ratio and center on output.
        Scale,
        #[allow(clippy::doc_lazy_continuation)]
        /// Switch output mode to the smallest mode that can fit the surface, add black borders to compensate size mismatch.
        Driver,
        #[allow(clippy::doc_lazy_continuation)]
        /// No upscaling, center on output and add black borders to compensate size mismatch.
        Fill,
        /// Fallback variant for undocumented entry values.
        ///
        /// Stored as an i64 to accommodate for both i32 and u32 reprs.
        Other(i64),
    }
    impl ::cosplay_codec::Enumeration<u32> for FullscreenMethod {
        fn from_repr(repr: u32) -> Self {
            #[allow(clippy::match_single_binding)]
            match repr {
                0 => FullscreenMethod::Default,
                1 => FullscreenMethod::Scale,
                2 => FullscreenMethod::Driver,
                3 => FullscreenMethod::Fill,
                other => FullscreenMethod::Other(other as i64),
            }
        }
        fn to_repr(&self) -> u32 {
            match self {
                FullscreenMethod::Default => 0,
                FullscreenMethod::Scale => 1,
                FullscreenMethod::Driver => 2,
                FullscreenMethod::Fill => 3,
                FullscreenMethod::Other(other) => *other as u32,
            }
        }
    }
    impl ::cosplay_codec::Enumeration<i32> for FullscreenMethod {
        fn from_repr(repr: i32) -> Self {
            #[allow(clippy::match_single_binding)]
            match repr {
                0 => FullscreenMethod::Default,
                1 => FullscreenMethod::Scale,
                2 => FullscreenMethod::Driver,
                3 => FullscreenMethod::Fill,
                other => FullscreenMethod::Other(other as i64),
            }
        }
        fn to_repr(&self) -> i32 {
            match self {
                FullscreenMethod::Default => 0,
                FullscreenMethod::Scale => 1,
                FullscreenMethod::Driver => 2,
                FullscreenMethod::Fill => 3,
                FullscreenMethod::Other(other) => *other as i32,
            }
        }
    }
}
pub mod wl_surface {
    #[allow(clippy::doc_lazy_continuation)]
    /// An onscreen surface.
    ///
    /// A surface is a rectangular area that may be displayed on zero
    /// or more outputs, and shown any number of times at the compositor's
    /// discretion. They can present wl_buffers, receive user input, and
    /// define a local coordinate system.
    ///
    /// The size of a surface (and relative positions on it) is described
    /// in surface-local coordinates, which may differ from the buffer
    /// coordinates of the pixel content, in case a buffer_transform
    /// or a buffer_scale is used.
    ///
    /// A surface without a "role" is fairly useless: a compositor does
    /// not know where, when or how to present it. The role is the
    /// purpose of a wl_surface. Examples of roles are a cursor for a
    /// pointer (as set by wl_pointer.set_cursor), a drag icon
    /// (wl_data_device.start_drag), a sub-surface
    /// (wl_subcompositor.get_subsurface), and a window as defined by a
    /// shell protocol (e.g. wl_shell.get_shell_surface).
    ///
    /// A surface can have only one role at a time. Initially a
    /// wl_surface does not have a role. Once a wl_surface is given a
    /// role, it is set permanently for the whole lifetime of the
    /// wl_surface object. Giving the current role again is allowed,
    /// unless explicitly forbidden by the relevant interface
    /// specification.
    ///
    /// Surface roles are given by requests in other interfaces such as
    /// wl_pointer.set_cursor. The request should explicitly mention
    /// that this request gives a role to a wl_surface. Often, this
    /// request also creates a new protocol object that represents the
    /// role and adds additional functionality to wl_surface. When a
    /// client wants to destroy a wl_surface, they must destroy this role
    /// object before the wl_surface, otherwise a defunct_role_object error is
    /// sent.
    ///
    /// Destroying the role object does not remove the role from the
    /// wl_surface, but it may stop the wl_surface from "playing the role".
    /// For instance, if a wl_subsurface object is destroyed, the wl_surface
    /// it was created for will be unmapped and forget its position and
    /// z-order. It is allowed to create a wl_subsurface for the same
    /// wl_surface again, but it is not allowed to use the wl_surface as
    /// a cursor (cursor is a different role than sub-surface, and role
    /// switching is not allowed).
    pub struct WlSurface;
    impl ::cosplay_codec::Interface for WlSurface {
        const NAME: &str = "wl_surface";
        const VERSION: u32 = 7u32;
        const FROZEN: bool = false;
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Delete surface.
    ///
    /// Deletes the surface and invalidates its object ID.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Destroy;
    impl ::cosplay_codec::Message for Destroy {
        type Interface = WlSurface;
        const OP_CODE: u16 = 0u16;
        const NAME: &str = "destroy";
    }
    impl ::cosplay_codec::EncodeMessage for Destroy {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {}
    }
    impl ::cosplay_codec::DecodeMessage for Destroy {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self)
        }
    }
    impl ::cosplay_codec::ReleaseRequest for WlSurface {
        type Message = Destroy;
        fn message() -> Self::Message {
            Destroy
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Set the surface contents.
    ///
    /// Set a buffer as the content of this surface.
    ///
    /// The new size of the surface is calculated based on the buffer
    /// size transformed by the inverse buffer_transform and the
    /// inverse buffer_scale. This means that at commit time the supplied
    /// buffer size must be an integer multiple of the buffer_scale. If
    /// that's not the case, an invalid_size error is sent.
    ///
    /// The x and y arguments specify the location of the new pending
    /// buffer's upper left corner, relative to the current buffer's upper
    /// left corner, in surface-local coordinates. In other words, the
    /// x and y, combined with the new surface size define in which
    /// directions the surface's size changes. Setting anything other than 0
    /// as x and y arguments is discouraged, and should instead be replaced
    /// with using the separate wl_surface.offset request.
    ///
    /// When the bound wl_surface version is 5 or higher, passing any
    /// non-zero x or y is a protocol violation, and will result in an
    /// 'invalid_offset' error being raised. The x and y arguments are ignored
    /// and do not change the pending state. To achieve equivalent semantics,
    /// use wl_surface.offset.
    ///
    /// Surface contents are double-buffered state, see wl_surface.commit.
    ///
    /// The initial surface contents are void; there is no content.
    /// wl_surface.attach assigns the given wl_buffer as the pending
    /// wl_buffer. wl_surface.commit makes the pending wl_buffer the new
    /// surface contents, and the size of the surface becomes the size
    /// calculated from the wl_buffer, as described above. After commit,
    /// there is no pending buffer until the next attach.
    ///
    /// Committing a pending wl_buffer allows the compositor to read the
    /// pixels in the wl_buffer. The compositor may access the pixels at
    /// any time after the wl_surface.commit request. When the compositor
    /// will not access the pixels anymore, it will send the
    /// wl_buffer.release event. Only after receiving wl_buffer.release,
    /// the client may reuse the wl_buffer. A wl_buffer that has been
    /// attached and then replaced by another attach instead of committed
    /// will not receive a release event, and is not used by the
    /// compositor.
    ///
    /// If a pending wl_buffer has been committed to more than one wl_surface,
    /// the delivery of wl_buffer.release events becomes undefined. A well
    /// behaved client should not rely on wl_buffer.release events in this
    /// case. Instead, clients hitting this case should use
    /// wl_surface.get_release or use a protocol extension providing per-commit
    /// release notifications (if none of these options are available, a
    /// fallback can be implemented by creating multiple wl_buffer objects from
    /// the same backing storage).
    ///
    /// Destroying the wl_buffer after wl_buffer.release does not change
    /// the surface contents. Destroying the wl_buffer before wl_buffer.release
    /// is allowed as long as the underlying buffer storage isn't re-used (this
    /// can happen e.g. on client process termination). However, if the client
    /// destroys the wl_buffer before receiving the wl_buffer.release event and
    /// mutates the underlying buffer storage, the surface contents become
    /// undefined immediately.
    ///
    /// If wl_surface.attach is sent with a NULL wl_buffer, the
    /// following wl_surface.commit will remove the surface content.
    ///
    /// If a pending wl_buffer has been destroyed, the result is not specified.
    /// Many compositors are known to remove the surface content on the following
    /// wl_surface.commit, but this behaviour is not universal. Clients seeking to
    /// maximise compatibility should not destroy pending buffers and should
    /// ensure that they explicitly remove content from surfaces, even after
    /// destroying buffers.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Attach {
        #[allow(clippy::doc_lazy_continuation)]
        /// Buffer of surface contents.
        pub buffer: ::std::option::Option<
            ::cosplay_codec::ObjectId<crate::wl_buffer::WlBuffer>,
        >,
        #[allow(clippy::doc_lazy_continuation)]
        /// Surface-local x coordinate.
        pub x: i32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Surface-local y coordinate.
        pub y: i32,
    }
    impl ::cosplay_codec::Message for Attach {
        type Interface = WlSurface;
        const OP_CODE: u16 = 1u16;
        const NAME: &str = "attach";
    }
    impl ::cosplay_codec::EncodeMessage for Attach {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.buffer, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.x, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.y, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for Attach {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                buffer: ::cosplay_codec::ParseArgument::parse(_bag)?,
                x: ::cosplay_codec::ParseArgument::parse(_bag)?,
                y: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Mark part of the surface damaged.
    ///
    /// This request is used to describe the regions where the pending
    /// buffer is different from the current surface contents, and where
    /// the surface therefore needs to be repainted. The compositor
    /// ignores the parts of the damage that fall outside of the surface.
    ///
    /// Damage is double-buffered state, see wl_surface.commit.
    ///
    /// The damage rectangle is specified in surface-local coordinates,
    /// where x and y specify the upper left corner of the damage rectangle.
    ///
    /// The initial value for pending damage is empty: no damage.
    /// wl_surface.damage adds pending damage: the new pending damage
    /// is the union of old pending damage and the given rectangle.
    ///
    /// wl_surface.commit assigns pending damage as the current damage,
    /// and clears pending damage. The server will clear the current
    /// damage as it repaints the surface.
    ///
    /// Note! New clients should not use this request. Instead damage can be
    /// posted with wl_surface.damage_buffer which uses buffer coordinates
    /// instead of surface coordinates.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Damage {
        #[allow(clippy::doc_lazy_continuation)]
        /// Surface-local x coordinate.
        pub x: i32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Surface-local y coordinate.
        pub y: i32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Width of damage rectangle.
        pub width: i32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Height of damage rectangle.
        pub height: i32,
    }
    impl ::cosplay_codec::Message for Damage {
        type Interface = WlSurface;
        const OP_CODE: u16 = 2u16;
        const NAME: &str = "damage";
    }
    impl ::cosplay_codec::EncodeMessage for Damage {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.x, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.y, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.width, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.height, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for Damage {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                x: ::cosplay_codec::ParseArgument::parse(_bag)?,
                y: ::cosplay_codec::ParseArgument::parse(_bag)?,
                width: ::cosplay_codec::ParseArgument::parse(_bag)?,
                height: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Request a frame throttling hint.
    ///
    /// Request a notification when it is a good time to start drawing a new
    /// frame, by creating a frame callback. This is useful for throttling
    /// redrawing operations, and driving animations.
    ///
    /// When a client is animating on a wl_surface, it can use the 'frame'
    /// request to get notified when it is a good time to draw and commit the
    /// next frame of animation. If the client commits an update earlier than
    /// that, it is likely that some updates will not make it to the display,
    /// and the client is wasting resources by drawing too often.
    ///
    /// The frame request will take effect on the next wl_surface.commit.
    /// The notification will only be posted for one frame unless
    /// requested again. For a wl_surface, the notifications are posted in
    /// the order the frame requests were committed.
    ///
    /// The server must send the notifications so that a client
    /// will not send excessive updates, while still allowing
    /// the highest possible update rate for clients that wait for the reply
    /// before drawing again. The server should give some time for the client
    /// to draw and commit after sending the frame callback events to let it
    /// hit the next output refresh.
    ///
    /// A server should avoid signaling the frame callbacks if the
    /// surface is not visible in any way, e.g. the surface is off-screen,
    /// or completely obscured by other opaque surfaces.
    ///
    /// The object returned by this request will be destroyed by the
    /// compositor after the callback is fired and as such the client must not
    /// attempt to use it after that point.
    ///
    /// The callback_data passed in the callback is the current time, in
    /// milliseconds, with an undefined base.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Frame {
        #[allow(clippy::doc_lazy_continuation)]
        /// Callback object for the frame request.
        pub callback: ::cosplay_codec::ObjectId<crate::wl_callback::WlCallback>,
    }
    impl ::cosplay_codec::Message for Frame {
        type Interface = WlSurface;
        const OP_CODE: u16 = 3u16;
        const NAME: &str = "frame";
    }
    impl ::cosplay_codec::EncodeMessage for Frame {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.callback, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for Frame {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                callback: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Set opaque region.
    ///
    /// This request sets the region of the surface that contains
    /// opaque content.
    ///
    /// The opaque region is an optimization hint for the compositor
    /// that lets it optimize the redrawing of content behind opaque
    /// regions.  Setting an opaque region is not required for correct
    /// behaviour, but marking transparent content as opaque will result
    /// in repaint artifacts.
    ///
    /// The opaque region is specified in surface-local coordinates.
    ///
    /// The compositor ignores the parts of the opaque region that fall
    /// outside of the surface.
    ///
    /// Opaque region is double-buffered state, see wl_surface.commit.
    ///
    /// wl_surface.set_opaque_region changes the pending opaque region.
    /// wl_surface.commit copies the pending region to the current region.
    /// Otherwise, the pending and current regions are never changed.
    ///
    /// The initial value for an opaque region is empty. Setting the pending
    /// opaque region has copy semantics, and the wl_region object can be
    /// destroyed immediately. A NULL wl_region causes the pending opaque
    /// region to be set to empty.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct SetOpaqueRegion {
        #[allow(clippy::doc_lazy_continuation)]
        /// Opaque region of the surface.
        pub region: ::std::option::Option<
            ::cosplay_codec::ObjectId<crate::wl_region::WlRegion>,
        >,
    }
    impl ::cosplay_codec::Message for SetOpaqueRegion {
        type Interface = WlSurface;
        const OP_CODE: u16 = 4u16;
        const NAME: &str = "set_opaque_region";
    }
    impl ::cosplay_codec::EncodeMessage for SetOpaqueRegion {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.region, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for SetOpaqueRegion {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                region: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Set input region.
    ///
    /// This request sets the region of the surface that can receive
    /// pointer and touch events.
    ///
    /// Input events happening outside of this region will try the next
    /// surface in the server surface stack. The compositor ignores the
    /// parts of the input region that fall outside of the surface.
    ///
    /// The input region is specified in surface-local coordinates.
    ///
    /// Input region is double-buffered state, see wl_surface.commit.
    ///
    /// wl_surface.set_input_region changes the pending input region.
    /// wl_surface.commit copies the pending region to the current region.
    /// Otherwise the pending and current regions are never changed,
    /// except cursor and icon surfaces are special cases, see
    /// wl_pointer.set_cursor and wl_data_device.start_drag.
    ///
    /// The initial value for an input region is infinite. That means the
    /// whole surface will accept input. Setting the pending input region
    /// has copy semantics, and the wl_region object can be destroyed
    /// immediately. A NULL wl_region causes the input region to be set
    /// to infinite.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct SetInputRegion {
        #[allow(clippy::doc_lazy_continuation)]
        /// Input region of the surface.
        pub region: ::std::option::Option<
            ::cosplay_codec::ObjectId<crate::wl_region::WlRegion>,
        >,
    }
    impl ::cosplay_codec::Message for SetInputRegion {
        type Interface = WlSurface;
        const OP_CODE: u16 = 5u16;
        const NAME: &str = "set_input_region";
    }
    impl ::cosplay_codec::EncodeMessage for SetInputRegion {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.region, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for SetInputRegion {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                region: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Commit pending surface state.
    ///
    /// Surface state (input, opaque, and damage regions, attached buffers,
    /// etc.) is double-buffered. Protocol requests modify the pending state,
    /// as opposed to the active state in use by the compositor.
    ///
    /// All requests that need a commit to become effective are documented
    /// to affect double-buffered state.
    ///
    /// Other interfaces may add further double-buffered surface state.
    ///
    /// A commit request atomically creates a Content Update (CU) from the
    /// pending state, even if the pending state has not been touched. The
    /// content update is placed at the end of a per-surface queue until it
    /// becomes active. After commit, the new pending state is as documented for
    /// each related request.
    ///
    /// A CU is either a Desync Content Update (DCU) or a Sync Content Update
    /// (SCU). If the surface is effectively synchronized at the commit request,
    /// it is a SCU, otherwise a DCU.
    ///
    /// When a surface transitions from effectively synchronized to effectively
    /// desynchronized, all SCUs in its queue which are not reachable by any
    /// DCU become DCUs and dependency edges from outside the queue to these CUs
    /// are removed.
    ///
    /// See wl_subsurface for the definition of 'effectively synchronized' and
    /// 'effectively desynchronized'.
    ///
    /// When a CU is placed in the queue, the CU has a dependency on the CU in
    /// front of it and to the SCU at end of the queue of every direct child
    /// surface if that SCU exists and does not have another dependent. This can
    /// form a directed acyclic graph of CUs with dependencies as edges.
    ///
    /// In addition to surface state, the CU can have constraints that must be
    /// satisfied before it can be applied. Other interfaces may add CU
    /// constraints.
    ///
    /// All DCUs which do not have a SCU in front of themselves in their queue,
    /// are candidates. If the graph that's reachable by a candidate does not
    /// have any unsatisfied constraints, the entire graph must be applied
    /// atomically.
    ///
    /// When a CU is applied, the wl_buffer is applied before all other state.
    /// This means that all coordinates in double-buffered state are relative to
    /// the newly attached wl_buffers, except for wl_surface.attach itself. If
    /// there is no newly attached wl_buffer, the coordinates are relative to
    /// the previous content update.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Commit;
    impl ::cosplay_codec::Message for Commit {
        type Interface = WlSurface;
        const OP_CODE: u16 = 6u16;
        const NAME: &str = "commit";
    }
    impl ::cosplay_codec::EncodeMessage for Commit {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {}
    }
    impl ::cosplay_codec::DecodeMessage for Commit {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self)
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Sets the buffer transformation.
    ///
    /// This request sets the transformation that the client has already applied
    /// to the content of the buffer. The accepted values for the transform
    /// parameter are the values for wl_output.transform.
    ///
    /// The compositor applies the inverse of this transformation whenever it
    /// uses the buffer contents.
    ///
    /// Buffer transform is double-buffered state, see wl_surface.commit.
    ///
    /// A newly created surface has its buffer transformation set to normal.
    ///
    /// wl_surface.set_buffer_transform changes the pending buffer
    /// transformation. wl_surface.commit copies the pending buffer
    /// transformation to the current one. Otherwise, the pending and current
    /// values are never changed.
    ///
    /// The purpose of this request is to allow clients to render content
    /// according to the output transform, thus permitting the compositor to
    /// use certain optimizations even if the display is rotated. Using
    /// hardware overlays and scanning out a client buffer for fullscreen
    /// surfaces are examples of such optimizations. Those optimizations are
    /// highly dependent on the compositor implementation, so the use of this
    /// request should be considered on a case-by-case basis.
    ///
    /// Note that if the transform value includes 90 or 270 degree rotation,
    /// the width of the buffer will become the surface height and the height
    /// of the buffer will become the surface width.
    ///
    /// If transform is not one of the values from the
    /// wl_output.transform enum the invalid_transform protocol error
    /// is raised.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct SetBufferTransform {
        #[allow(clippy::doc_lazy_continuation)]
        /// Transform for interpreting buffer contents.
        pub transform: ::cosplay_codec::EnumArg<crate::wl_output::Transform, i32>,
    }
    impl ::cosplay_codec::Message for SetBufferTransform {
        type Interface = WlSurface;
        const OP_CODE: u16 = 7u16;
        const NAME: &str = "set_buffer_transform";
    }
    impl ::cosplay_codec::EncodeMessage for SetBufferTransform {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.transform, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for SetBufferTransform {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                transform: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Sets the buffer scaling factor.
    ///
    /// This request sets an optional scaling factor on how the compositor
    /// interprets the contents of the buffer attached to the window.
    ///
    /// Buffer scale is double-buffered state, see wl_surface.commit.
    ///
    /// A newly created surface has its buffer scale set to 1.
    ///
    /// wl_surface.set_buffer_scale changes the pending buffer scale.
    /// wl_surface.commit copies the pending buffer scale to the current one.
    /// Otherwise, the pending and current values are never changed.
    ///
    /// The purpose of this request is to allow clients to supply higher
    /// resolution buffer data for use on high resolution outputs. It is
    /// intended that you pick the same buffer scale as the scale of the
    /// output that the surface is displayed on. This means the compositor
    /// can avoid scaling when rendering the surface on that output.
    ///
    /// Note that if the scale is larger than 1, then you have to attach
    /// a buffer that is larger (by a factor of scale in each dimension)
    /// than the desired surface size.
    ///
    /// If scale is not greater than 0 the invalid_scale protocol error is
    /// raised.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct SetBufferScale {
        #[allow(clippy::doc_lazy_continuation)]
        /// Scale for interpreting buffer contents.
        pub scale: i32,
    }
    impl ::cosplay_codec::Message for SetBufferScale {
        type Interface = WlSurface;
        const OP_CODE: u16 = 8u16;
        const NAME: &str = "set_buffer_scale";
    }
    impl ::cosplay_codec::EncodeMessage for SetBufferScale {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.scale, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for SetBufferScale {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                scale: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Mark part of the surface damaged using buffer coordinates.
    ///
    /// This request is used to describe the regions where the pending
    /// buffer is different from the current surface contents, and where
    /// the surface therefore needs to be repainted. The compositor
    /// ignores the parts of the damage that fall outside of the surface.
    ///
    /// Damage is double-buffered state, see wl_surface.commit.
    ///
    /// The damage rectangle is specified in buffer coordinates,
    /// where x and y specify the upper left corner of the damage rectangle.
    ///
    /// The initial value for pending damage is empty: no damage.
    /// wl_surface.damage_buffer adds pending damage: the new pending
    /// damage is the union of old pending damage and the given rectangle.
    ///
    /// wl_surface.commit assigns pending damage as the current damage,
    /// and clears pending damage. The server will clear the current
    /// damage as it repaints the surface.
    ///
    /// This request differs from wl_surface.damage in only one way - it
    /// takes damage in buffer coordinates instead of surface-local
    /// coordinates. While this generally is more intuitive than surface
    /// coordinates, it is especially desirable when using wp_viewport
    /// or when a drawing library (like EGL) is unaware of buffer scale
    /// and buffer transform.
    ///
    /// Note: Because buffer transformation changes and damage requests may
    /// be interleaved in the protocol stream, it is impossible to determine
    /// the actual mapping between surface and buffer damage until
    /// wl_surface.commit time. Therefore, compositors wishing to take both
    /// kinds of damage into account will have to accumulate damage from the
    /// two requests separately and only transform from one to the other
    /// after receiving the wl_surface.commit.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct DamageBuffer {
        #[allow(clippy::doc_lazy_continuation)]
        /// Buffer-local x coordinate.
        pub x: i32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Buffer-local y coordinate.
        pub y: i32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Width of damage rectangle.
        pub width: i32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Height of damage rectangle.
        pub height: i32,
    }
    impl ::cosplay_codec::Message for DamageBuffer {
        type Interface = WlSurface;
        const OP_CODE: u16 = 9u16;
        const NAME: &str = "damage_buffer";
    }
    impl ::cosplay_codec::EncodeMessage for DamageBuffer {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.x, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.y, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.width, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.height, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for DamageBuffer {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                x: ::cosplay_codec::ParseArgument::parse(_bag)?,
                y: ::cosplay_codec::ParseArgument::parse(_bag)?,
                width: ::cosplay_codec::ParseArgument::parse(_bag)?,
                height: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Set the surface contents offset.
    ///
    /// The x and y arguments specify the location of the new pending
    /// buffer's upper left corner, relative to the current buffer's upper
    /// left corner, in surface-local coordinates. In other words, the
    /// x and y, combined with the new surface size define in which
    /// directions the surface's size changes.
    ///
    /// The exact semantics of wl_surface.offset are role-specific. Refer to
    /// the documentation of specific roles for more information.
    ///
    /// Surface location offset is double-buffered state, see
    /// wl_surface.commit.
    ///
    /// This request is semantically equivalent to and the replaces the x and y
    /// arguments in the wl_surface.attach request in wl_surface versions prior
    /// to 5. See wl_surface.attach for details.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Offset {
        #[allow(clippy::doc_lazy_continuation)]
        /// Surface-local x coordinate.
        pub x: i32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Surface-local y coordinate.
        pub y: i32,
    }
    impl ::cosplay_codec::Message for Offset {
        type Interface = WlSurface;
        const OP_CODE: u16 = 10u16;
        const NAME: &str = "offset";
    }
    impl ::cosplay_codec::EncodeMessage for Offset {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.x, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.y, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for Offset {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                x: ::cosplay_codec::ParseArgument::parse(_bag)?,
                y: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Get a release callback.
    ///
    /// Create a callback for the release of the buffer attached by the client
    /// with wl_surface.attach.
    ///
    /// The compositor will release the buffer when it has finished its usage of
    /// the underlying storage for the relevant commit. Once the client receives
    /// this event, and assuming the associated buffer is not pending release
    /// from other wl_surface.commit requests, the client can safely re-use the
    /// buffer.
    ///
    /// Release callbacks are double-buffered state, and will be associated
    /// with the pending buffer at wl_surface.commit time.
    ///
    /// The callback_data passed in the wl_callback.done event is unused and
    /// is always zero.
    ///
    /// Sending this request without attaching a non-null buffer in the same
    /// content update is a protocol error. The compositor will send the
    /// no_buffer error in this case.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct GetRelease {
        #[allow(clippy::doc_lazy_continuation)]
        /// Callback object for the release.
        pub callback: ::cosplay_codec::ObjectId<crate::wl_callback::WlCallback>,
    }
    impl ::cosplay_codec::Message for GetRelease {
        type Interface = WlSurface;
        const OP_CODE: u16 = 11u16;
        const NAME: &str = "get_release";
    }
    impl ::cosplay_codec::EncodeMessage for GetRelease {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.callback, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for GetRelease {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                callback: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[derive(Debug)]
    pub enum WlSurfaceRequest {
        Destroy(Destroy),
        Attach(Attach),
        Damage(Damage),
        Frame(Frame),
        SetOpaqueRegion(SetOpaqueRegion),
        SetInputRegion(SetInputRegion),
        Commit(Commit),
        SetBufferTransform(SetBufferTransform),
        SetBufferScale(SetBufferScale),
        DamageBuffer(DamageBuffer),
        Offset(Offset),
        GetRelease(GetRelease),
    }
    impl ::cosplay_codec::Inbound<::cosplay_codec::Request> for WlSurface {
        type Enum = WlSurfaceRequest;
        fn from_opaque(
            message: ::cosplay_codec::OpaqueMessage,
        ) -> Result<Self::Enum, ::cosplay_codec::IntoInboundError> {
            #[allow(clippy::match_single_binding)]
            match message.opcode() {
                <Destroy as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlSurfaceRequest::Destroy)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<Destroy>,
                        )
                }
                <Attach as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlSurfaceRequest::Attach)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<Attach>,
                        )
                }
                <Damage as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlSurfaceRequest::Damage)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<Damage>,
                        )
                }
                <Frame as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlSurfaceRequest::Frame)
                        .map_err(::cosplay_codec::IntoInboundError::from_decode::<Frame>)
                }
                <SetOpaqueRegion as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlSurfaceRequest::SetOpaqueRegion)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<
                                SetOpaqueRegion,
                            >,
                        )
                }
                <SetInputRegion as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlSurfaceRequest::SetInputRegion)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<
                                SetInputRegion,
                            >,
                        )
                }
                <Commit as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlSurfaceRequest::Commit)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<Commit>,
                        )
                }
                <SetBufferTransform as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlSurfaceRequest::SetBufferTransform)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<
                                SetBufferTransform,
                            >,
                        )
                }
                <SetBufferScale as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlSurfaceRequest::SetBufferScale)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<
                                SetBufferScale,
                            >,
                        )
                }
                <DamageBuffer as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlSurfaceRequest::DamageBuffer)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<
                                DamageBuffer,
                            >,
                        )
                }
                <Offset as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlSurfaceRequest::Offset)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<Offset>,
                        )
                }
                <GetRelease as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlSurfaceRequest::GetRelease)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<GetRelease>,
                        )
                }
                _ => Err(::cosplay_codec::IntoInboundError::UnknownOpcode(message)),
            }
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Surface enters an output.
    ///
    /// This is emitted whenever a surface's creation, movement, or resizing
    /// results in some part of it being within the scanout region of an
    /// output.
    ///
    /// Note that a surface may be overlapping with zero or more outputs.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Enter {
        #[allow(clippy::doc_lazy_continuation)]
        /// Output entered by the surface.
        pub output: ::cosplay_codec::ObjectId<crate::wl_output::WlOutput>,
    }
    impl ::cosplay_codec::Message for Enter {
        type Interface = WlSurface;
        const OP_CODE: u16 = 0u16;
        const NAME: &str = "enter";
    }
    impl ::cosplay_codec::EncodeMessage for Enter {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.output, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for Enter {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                output: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Surface leaves an output.
    ///
    /// This is emitted whenever a surface's creation, movement, or resizing
    /// results in it no longer having any part of it within the scanout region
    /// of an output.
    ///
    /// Clients should not use the number of outputs the surface is on for frame
    /// throttling purposes. The surface might be hidden even if no leave event
    /// has been sent, and the compositor might expect new surface content
    /// updates even if no enter event has been sent. The frame event should be
    /// used instead.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Leave {
        #[allow(clippy::doc_lazy_continuation)]
        /// Output left by the surface.
        pub output: ::cosplay_codec::ObjectId<crate::wl_output::WlOutput>,
    }
    impl ::cosplay_codec::Message for Leave {
        type Interface = WlSurface;
        const OP_CODE: u16 = 1u16;
        const NAME: &str = "leave";
    }
    impl ::cosplay_codec::EncodeMessage for Leave {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.output, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for Leave {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                output: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Preferred buffer scale for the surface.
    ///
    /// This event indicates the preferred buffer scale for this surface. It is
    /// sent whenever the compositor's preference changes.
    ///
    /// Before receiving this event the preferred buffer scale for this surface
    /// is 1.
    ///
    /// It is intended that scaling aware clients use this event to scale their
    /// content and use wl_surface.set_buffer_scale to indicate the scale they
    /// have rendered with. This allows clients to supply a higher detail
    /// buffer.
    ///
    /// The compositor shall emit a scale value greater than 0.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct PreferredBufferScale {
        #[allow(clippy::doc_lazy_continuation)]
        /// Preferred scaling factor.
        pub factor: i32,
    }
    impl ::cosplay_codec::Message for PreferredBufferScale {
        type Interface = WlSurface;
        const OP_CODE: u16 = 2u16;
        const NAME: &str = "preferred_buffer_scale";
    }
    impl ::cosplay_codec::EncodeMessage for PreferredBufferScale {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.factor, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for PreferredBufferScale {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                factor: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Preferred buffer transform for the surface.
    ///
    /// This event indicates the preferred buffer transform for this surface.
    /// It is sent whenever the compositor's preference changes.
    ///
    /// Before receiving this event the preferred buffer transform for this
    /// surface is normal.
    ///
    /// Applying this transformation to the surface buffer contents and using
    /// wl_surface.set_buffer_transform might allow the compositor to use the
    /// surface buffer more efficiently.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct PreferredBufferTransform {
        #[allow(clippy::doc_lazy_continuation)]
        /// Preferred transform.
        pub transform: ::cosplay_codec::EnumArg<crate::wl_output::Transform, u32>,
    }
    impl ::cosplay_codec::Message for PreferredBufferTransform {
        type Interface = WlSurface;
        const OP_CODE: u16 = 3u16;
        const NAME: &str = "preferred_buffer_transform";
    }
    impl ::cosplay_codec::EncodeMessage for PreferredBufferTransform {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.transform, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for PreferredBufferTransform {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                transform: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[derive(Debug)]
    pub enum WlSurfaceEvent {
        Enter(Enter),
        Leave(Leave),
        PreferredBufferScale(PreferredBufferScale),
        PreferredBufferTransform(PreferredBufferTransform),
    }
    impl ::cosplay_codec::Inbound<::cosplay_codec::Event> for WlSurface {
        type Enum = WlSurfaceEvent;
        fn from_opaque(
            message: ::cosplay_codec::OpaqueMessage,
        ) -> Result<Self::Enum, ::cosplay_codec::IntoInboundError> {
            #[allow(clippy::match_single_binding)]
            match message.opcode() {
                <Enter as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlSurfaceEvent::Enter)
                        .map_err(::cosplay_codec::IntoInboundError::from_decode::<Enter>)
                }
                <Leave as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlSurfaceEvent::Leave)
                        .map_err(::cosplay_codec::IntoInboundError::from_decode::<Leave>)
                }
                <PreferredBufferScale as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlSurfaceEvent::PreferredBufferScale)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<
                                PreferredBufferScale,
                            >,
                        )
                }
                <PreferredBufferTransform as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlSurfaceEvent::PreferredBufferTransform)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<
                                PreferredBufferTransform,
                            >,
                        )
                }
                _ => Err(::cosplay_codec::IntoInboundError::UnknownOpcode(message)),
            }
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Wl_surface error values.
    ///
    /// These errors can be emitted in response to wl_surface requests.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum Error {
        #[allow(clippy::doc_lazy_continuation)]
        /// Buffer scale value is invalid.
        InvalidScale,
        #[allow(clippy::doc_lazy_continuation)]
        /// Buffer transform value is invalid.
        InvalidTransform,
        #[allow(clippy::doc_lazy_continuation)]
        /// Buffer size is invalid.
        InvalidSize,
        #[allow(clippy::doc_lazy_continuation)]
        /// Buffer offset is invalid.
        InvalidOffset,
        #[allow(clippy::doc_lazy_continuation)]
        /// Surface was destroyed before its role object.
        DefunctRoleObject,
        #[allow(clippy::doc_lazy_continuation)]
        /// No buffer was attached.
        NoBuffer,
        /// Fallback variant for undocumented entry values.
        ///
        /// Stored as an i64 to accommodate for both i32 and u32 reprs.
        Other(i64),
    }
    impl ::cosplay_codec::Enumeration<u32> for Error {
        fn from_repr(repr: u32) -> Self {
            #[allow(clippy::match_single_binding)]
            match repr {
                0 => Error::InvalidScale,
                1 => Error::InvalidTransform,
                2 => Error::InvalidSize,
                3 => Error::InvalidOffset,
                4 => Error::DefunctRoleObject,
                5 => Error::NoBuffer,
                other => Error::Other(other as i64),
            }
        }
        fn to_repr(&self) -> u32 {
            match self {
                Error::InvalidScale => 0,
                Error::InvalidTransform => 1,
                Error::InvalidSize => 2,
                Error::InvalidOffset => 3,
                Error::DefunctRoleObject => 4,
                Error::NoBuffer => 5,
                Error::Other(other) => *other as u32,
            }
        }
    }
    impl ::cosplay_codec::Enumeration<i32> for Error {
        fn from_repr(repr: i32) -> Self {
            #[allow(clippy::match_single_binding)]
            match repr {
                0 => Error::InvalidScale,
                1 => Error::InvalidTransform,
                2 => Error::InvalidSize,
                3 => Error::InvalidOffset,
                4 => Error::DefunctRoleObject,
                5 => Error::NoBuffer,
                other => Error::Other(other as i64),
            }
        }
        fn to_repr(&self) -> i32 {
            match self {
                Error::InvalidScale => 0,
                Error::InvalidTransform => 1,
                Error::InvalidSize => 2,
                Error::InvalidOffset => 3,
                Error::DefunctRoleObject => 4,
                Error::NoBuffer => 5,
                Error::Other(other) => *other as i32,
            }
        }
    }
}
pub mod wl_seat {
    #[allow(clippy::doc_lazy_continuation)]
    /// Group of input devices.
    ///
    /// A seat is a group of keyboards, pointer and touch devices. This
    /// object is published as a global during start up, or when such a
    /// device is hot plugged.  A seat typically has a pointer and
    /// maintains a keyboard focus and a pointer focus.
    pub struct WlSeat;
    impl ::cosplay_codec::Interface for WlSeat {
        const NAME: &str = "wl_seat";
        const VERSION: u32 = 11u32;
        const FROZEN: bool = false;
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Return pointer object.
    ///
    /// The ID provided will be initialized to the wl_pointer interface
    /// for this seat.
    ///
    /// This request only takes effect if the seat has the pointer
    /// capability, or has had the pointer capability in the past.
    /// It is a protocol violation to issue this request on a seat that has
    /// never had the pointer capability. The missing_capability error will
    /// be sent in this case.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct GetPointer {
        #[allow(clippy::doc_lazy_continuation)]
        /// Seat pointer.
        pub id: ::cosplay_codec::ObjectId<crate::wl_pointer::WlPointer>,
    }
    impl ::cosplay_codec::Message for GetPointer {
        type Interface = WlSeat;
        const OP_CODE: u16 = 0u16;
        const NAME: &str = "get_pointer";
    }
    impl ::cosplay_codec::EncodeMessage for GetPointer {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.id, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for GetPointer {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                id: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Return keyboard object.
    ///
    /// The ID provided will be initialized to the wl_keyboard interface
    /// for this seat.
    ///
    /// This request only takes effect if the seat has the keyboard
    /// capability, or has had the keyboard capability in the past.
    /// It is a protocol violation to issue this request on a seat that has
    /// never had the keyboard capability. The missing_capability error will
    /// be sent in this case.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct GetKeyboard {
        #[allow(clippy::doc_lazy_continuation)]
        /// Seat keyboard.
        pub id: ::cosplay_codec::ObjectId<crate::wl_keyboard::WlKeyboard>,
    }
    impl ::cosplay_codec::Message for GetKeyboard {
        type Interface = WlSeat;
        const OP_CODE: u16 = 1u16;
        const NAME: &str = "get_keyboard";
    }
    impl ::cosplay_codec::EncodeMessage for GetKeyboard {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.id, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for GetKeyboard {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                id: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Return touch object.
    ///
    /// The ID provided will be initialized to the wl_touch interface
    /// for this seat.
    ///
    /// This request only takes effect if the seat has the touch
    /// capability, or has had the touch capability in the past.
    /// It is a protocol violation to issue this request on a seat that has
    /// never had the touch capability. The missing_capability error will
    /// be sent in this case.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct GetTouch {
        #[allow(clippy::doc_lazy_continuation)]
        /// Seat touch interface.
        pub id: ::cosplay_codec::ObjectId<crate::wl_touch::WlTouch>,
    }
    impl ::cosplay_codec::Message for GetTouch {
        type Interface = WlSeat;
        const OP_CODE: u16 = 2u16;
        const NAME: &str = "get_touch";
    }
    impl ::cosplay_codec::EncodeMessage for GetTouch {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.id, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for GetTouch {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                id: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Release the seat object.
    ///
    /// Using this request a client can tell the server that it is not going to
    /// use the seat object anymore.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Release;
    impl ::cosplay_codec::Message for Release {
        type Interface = WlSeat;
        const OP_CODE: u16 = 3u16;
        const NAME: &str = "release";
    }
    impl ::cosplay_codec::EncodeMessage for Release {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {}
    }
    impl ::cosplay_codec::DecodeMessage for Release {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self)
        }
    }
    impl ::cosplay_codec::ReleaseRequest for WlSeat {
        type Message = Release;
        fn message() -> Self::Message {
            Release
        }
    }
    #[derive(Debug)]
    pub enum WlSeatRequest {
        GetPointer(GetPointer),
        GetKeyboard(GetKeyboard),
        GetTouch(GetTouch),
        Release(Release),
    }
    impl ::cosplay_codec::Inbound<::cosplay_codec::Request> for WlSeat {
        type Enum = WlSeatRequest;
        fn from_opaque(
            message: ::cosplay_codec::OpaqueMessage,
        ) -> Result<Self::Enum, ::cosplay_codec::IntoInboundError> {
            #[allow(clippy::match_single_binding)]
            match message.opcode() {
                <GetPointer as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlSeatRequest::GetPointer)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<GetPointer>,
                        )
                }
                <GetKeyboard as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlSeatRequest::GetKeyboard)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<GetKeyboard>,
                        )
                }
                <GetTouch as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlSeatRequest::GetTouch)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<GetTouch>,
                        )
                }
                <Release as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlSeatRequest::Release)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<Release>,
                        )
                }
                _ => Err(::cosplay_codec::IntoInboundError::UnknownOpcode(message)),
            }
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Seat capabilities changed.
    ///
    /// This is sent on binding to the seat global or whenever a seat gains
    /// or loses the pointer, keyboard or touch capabilities.
    /// The argument is a capability enum containing the complete set of
    /// capabilities this seat has.
    ///
    /// When the pointer capability is added, a client may create a
    /// wl_pointer object using the wl_seat.get_pointer request. This object
    /// will receive pointer events until the capability is removed in the
    /// future.
    ///
    /// When the pointer capability is removed, a client should destroy the
    /// wl_pointer objects associated with the seat where the capability was
    /// removed, using the wl_pointer.release request. No further pointer
    /// events will be received on these objects.
    ///
    /// In some compositors, if a seat regains the pointer capability and a
    /// client has a previously obtained wl_pointer object of version 4 or
    /// less, that object may start sending pointer events again. This
    /// behavior is considered a misinterpretation of the intended behavior
    /// and must not be relied upon by the client. wl_pointer objects of
    /// version 5 or later must not send events if created before the most
    /// recent event notifying the client of an added pointer capability.
    ///
    /// The above behavior also applies to wl_keyboard and wl_touch with the
    /// keyboard and touch capabilities, respectively.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Capabilities {
        #[allow(clippy::doc_lazy_continuation)]
        /// Capabilities of the seat.
        pub capabilities: ::cosplay_codec::EnumArg<Capability, u32>,
    }
    impl ::cosplay_codec::Message for Capabilities {
        type Interface = WlSeat;
        const OP_CODE: u16 = 0u16;
        const NAME: &str = "capabilities";
    }
    impl ::cosplay_codec::EncodeMessage for Capabilities {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.capabilities, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for Capabilities {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                capabilities: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Unique identifier for this seat.
    ///
    /// In a multi-seat configuration the seat name can be used by clients to
    /// help identify which physical devices the seat represents.
    ///
    /// The seat name is a UTF-8 string with no convention defined for its
    /// contents. Each name is unique among all wl_seat globals. The name is
    /// only guaranteed to be unique for the current compositor instance.
    ///
    /// The same seat names are used for all clients. Thus, the name can be
    /// shared across processes to refer to a specific wl_seat global.
    ///
    /// The name event is sent after binding to the seat global, and should be sent
    /// before announcing capabilities. This event is only sent once per seat object,
    /// and the name does not change over the lifetime of the wl_seat global.
    ///
    /// Compositors may re-use the same seat name if the wl_seat global is
    /// destroyed and re-created later.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Name {
        #[allow(clippy::doc_lazy_continuation)]
        /// Seat identifier.
        pub name: ::std::string::String,
    }
    impl ::cosplay_codec::Message for Name {
        type Interface = WlSeat;
        const OP_CODE: u16 = 1u16;
        const NAME: &str = "name";
    }
    impl ::cosplay_codec::EncodeMessage for Name {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.name, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for Name {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                name: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[derive(Debug)]
    pub enum WlSeatEvent {
        Capabilities(Capabilities),
        Name(Name),
    }
    impl ::cosplay_codec::Inbound<::cosplay_codec::Event> for WlSeat {
        type Enum = WlSeatEvent;
        fn from_opaque(
            message: ::cosplay_codec::OpaqueMessage,
        ) -> Result<Self::Enum, ::cosplay_codec::IntoInboundError> {
            #[allow(clippy::match_single_binding)]
            match message.opcode() {
                <Capabilities as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlSeatEvent::Capabilities)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<
                                Capabilities,
                            >,
                        )
                }
                <Name as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlSeatEvent::Name)
                        .map_err(::cosplay_codec::IntoInboundError::from_decode::<Name>)
                }
                _ => Err(::cosplay_codec::IntoInboundError::UnknownOpcode(message)),
            }
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Seat capability bitmask.
    ///
    /// This is a bitmask of capabilities this seat has; if a member is
    /// set, then it is present on the seat.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct Capability(u32);
    impl Capability {
        #[allow(clippy::doc_lazy_continuation)]
        /// The seat has pointer devices.
        pub const POINTER: Capability = Capability(1);
        #[allow(clippy::doc_lazy_continuation)]
        /// The seat has one or more keyboards.
        pub const KEYBOARD: Capability = Capability(2);
        #[allow(clippy::doc_lazy_continuation)]
        /// The seat has touch devices.
        pub const TOUCH: Capability = Capability(4);
        /// Create an empty instance with its internal value set to zero.
        pub const fn empty() -> Self {
            Capability(0)
        }
        /// Get the internal bitfield value.
        pub const fn bits(&self) -> u32 {
            self.0
        }
        pub const fn contains(&self, other: Self) -> bool {
            (self.0 & other.0) == other.0
        }
    }
    impl ::std::ops::BitOr for Capability {
        type Output = Self;
        fn bitor(self, rhs: Self) -> Self {
            Capability(self.0 | rhs.0)
        }
    }
    impl ::std::ops::BitAnd for Capability {
        type Output = Self;
        fn bitand(self, rhs: Self) -> Self {
            Capability(self.0 & rhs.0)
        }
    }
    impl ::std::ops::Sub for Capability {
        type Output = Self;
        fn sub(self, rhs: Self) -> Self {
            Capability(self.0 & !rhs.0)
        }
    }
    impl ::cosplay_codec::Enumeration<u32> for Capability {
        fn from_repr(repr: u32) -> Self {
            Self(repr)
        }
        fn to_repr(&self) -> u32 {
            self.0
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Wl_seat error values.
    ///
    /// These errors can be emitted in response to wl_seat requests.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum Error {
        #[allow(clippy::doc_lazy_continuation)]
        /// Get_pointer, get_keyboard or get_touch called on seat without the matching capability.
        MissingCapability,
        /// Fallback variant for undocumented entry values.
        ///
        /// Stored as an i64 to accommodate for both i32 and u32 reprs.
        Other(i64),
    }
    impl ::cosplay_codec::Enumeration<u32> for Error {
        fn from_repr(repr: u32) -> Self {
            #[allow(clippy::match_single_binding)]
            match repr {
                0 => Error::MissingCapability,
                other => Error::Other(other as i64),
            }
        }
        fn to_repr(&self) -> u32 {
            match self {
                Error::MissingCapability => 0,
                Error::Other(other) => *other as u32,
            }
        }
    }
    impl ::cosplay_codec::Enumeration<i32> for Error {
        fn from_repr(repr: i32) -> Self {
            #[allow(clippy::match_single_binding)]
            match repr {
                0 => Error::MissingCapability,
                other => Error::Other(other as i64),
            }
        }
        fn to_repr(&self) -> i32 {
            match self {
                Error::MissingCapability => 0,
                Error::Other(other) => *other as i32,
            }
        }
    }
}
pub mod wl_pointer {
    #[allow(clippy::doc_lazy_continuation)]
    /// Pointer input device.
    ///
    /// The wl_pointer interface represents one or more input devices,
    /// such as mice, which control the pointer location and pointer_focus
    /// of a seat.
    ///
    /// The wl_pointer interface generates motion, enter and leave
    /// events for the surfaces that the pointer is located over,
    /// and button and axis events for button presses, button releases
    /// and scrolling.
    pub struct WlPointer;
    impl ::cosplay_codec::Interface for WlPointer {
        const NAME: &str = "wl_pointer";
        const VERSION: u32 = 11u32;
        const FROZEN: bool = false;
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Set the pointer surface.
    ///
    /// Set the pointer surface, i.e., the surface that contains the
    /// pointer image (cursor). This request gives the surface the role
    /// of a cursor. If the surface already has another role, it raises
    /// a protocol error.
    ///
    /// The cursor actually changes only if the pointer
    /// focus for this device is one of the requesting client's surfaces
    /// or the surface parameter is the current pointer surface. If
    /// there was a previous surface set with this request it is
    /// replaced. If surface is NULL, the pointer image is hidden.
    ///
    /// The parameters hotspot_x and hotspot_y define the position of
    /// the pointer surface relative to the pointer location. Its
    /// top-left corner is always at (x, y) - (hotspot_x, hotspot_y),
    /// where (x, y) are the coordinates of the pointer location, in
    /// surface-local coordinates.
    ///
    /// On wl_surface.offset requests to the pointer surface, hotspot_x
    /// and hotspot_y are decremented by the x and y parameters
    /// passed to the request. The offset must be applied by
    /// wl_surface.commit as usual.
    ///
    /// The hotspot can also be updated by passing the currently set
    /// pointer surface to this request with new values for hotspot_x
    /// and hotspot_y.
    ///
    /// The input region is ignored for wl_surfaces with the role of
    /// a cursor. When the use as a cursor ends, the wl_surface is
    /// unmapped.
    ///
    /// The serial parameter must match the latest wl_pointer.enter
    /// serial number sent to the client. Otherwise the request will be
    /// ignored.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct SetCursor {
        #[allow(clippy::doc_lazy_continuation)]
        /// Serial number of the enter event.
        pub serial: u32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Pointer surface.
        pub surface: ::std::option::Option<
            ::cosplay_codec::ObjectId<crate::wl_surface::WlSurface>,
        >,
        #[allow(clippy::doc_lazy_continuation)]
        /// Surface-local x coordinate.
        pub hotspot_x: i32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Surface-local y coordinate.
        pub hotspot_y: i32,
    }
    impl ::cosplay_codec::Message for SetCursor {
        type Interface = WlPointer;
        const OP_CODE: u16 = 0u16;
        const NAME: &str = "set_cursor";
    }
    impl ::cosplay_codec::EncodeMessage for SetCursor {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.serial, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.surface, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.hotspot_x, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.hotspot_y, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for SetCursor {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                serial: ::cosplay_codec::ParseArgument::parse(_bag)?,
                surface: ::cosplay_codec::ParseArgument::parse(_bag)?,
                hotspot_x: ::cosplay_codec::ParseArgument::parse(_bag)?,
                hotspot_y: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Release the pointer object.
    ///
    /// Using this request a client can tell the server that it is not going to
    /// use the pointer object anymore.
    ///
    /// This request destroys the pointer proxy object, so clients must not call
    /// wl_pointer_destroy() after using this request.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Release;
    impl ::cosplay_codec::Message for Release {
        type Interface = WlPointer;
        const OP_CODE: u16 = 1u16;
        const NAME: &str = "release";
    }
    impl ::cosplay_codec::EncodeMessage for Release {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {}
    }
    impl ::cosplay_codec::DecodeMessage for Release {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self)
        }
    }
    impl ::cosplay_codec::ReleaseRequest for WlPointer {
        type Message = Release;
        fn message() -> Self::Message {
            Release
        }
    }
    #[derive(Debug)]
    pub enum WlPointerRequest {
        SetCursor(SetCursor),
        Release(Release),
    }
    impl ::cosplay_codec::Inbound<::cosplay_codec::Request> for WlPointer {
        type Enum = WlPointerRequest;
        fn from_opaque(
            message: ::cosplay_codec::OpaqueMessage,
        ) -> Result<Self::Enum, ::cosplay_codec::IntoInboundError> {
            #[allow(clippy::match_single_binding)]
            match message.opcode() {
                <SetCursor as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlPointerRequest::SetCursor)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<SetCursor>,
                        )
                }
                <Release as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlPointerRequest::Release)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<Release>,
                        )
                }
                _ => Err(::cosplay_codec::IntoInboundError::UnknownOpcode(message)),
            }
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Enter event.
    ///
    /// Notification that this seat's pointer is focused on a certain
    /// surface.
    ///
    /// When a seat's focus enters a surface, the pointer image
    /// is undefined and a client should respond to this event by setting
    /// an appropriate pointer image with the set_cursor request.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Enter {
        #[allow(clippy::doc_lazy_continuation)]
        /// Serial number of the enter event.
        pub serial: u32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Surface entered by the pointer.
        pub surface: ::cosplay_codec::ObjectId<crate::wl_surface::WlSurface>,
        #[allow(clippy::doc_lazy_continuation)]
        /// Surface-local x coordinate.
        pub surface_x: ::cosplay_codec::Fixed,
        #[allow(clippy::doc_lazy_continuation)]
        /// Surface-local y coordinate.
        pub surface_y: ::cosplay_codec::Fixed,
    }
    impl ::cosplay_codec::Message for Enter {
        type Interface = WlPointer;
        const OP_CODE: u16 = 0u16;
        const NAME: &str = "enter";
    }
    impl ::cosplay_codec::EncodeMessage for Enter {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.serial, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.surface, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.surface_x, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.surface_y, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for Enter {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                serial: ::cosplay_codec::ParseArgument::parse(_bag)?,
                surface: ::cosplay_codec::ParseArgument::parse(_bag)?,
                surface_x: ::cosplay_codec::ParseArgument::parse(_bag)?,
                surface_y: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Leave event.
    ///
    /// Notification that this seat's pointer is no longer focused on
    /// a certain surface.
    /// Unless there is an enter event on another surface in the same frame,
    /// the client should assume the button state is reset, in other words
    /// that no buttons are pressed.
    /// Note that this is different from the buttons being released, the
    /// client should avoid triggering actions in response to this.
    ///
    /// The leave notification is sent before the enter notification
    /// for the new focus.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Leave {
        #[allow(clippy::doc_lazy_continuation)]
        /// Serial number of the leave event.
        pub serial: u32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Surface left by the pointer.
        pub surface: ::cosplay_codec::ObjectId<crate::wl_surface::WlSurface>,
    }
    impl ::cosplay_codec::Message for Leave {
        type Interface = WlPointer;
        const OP_CODE: u16 = 1u16;
        const NAME: &str = "leave";
    }
    impl ::cosplay_codec::EncodeMessage for Leave {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.serial, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.surface, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for Leave {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                serial: ::cosplay_codec::ParseArgument::parse(_bag)?,
                surface: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Pointer motion event.
    ///
    /// Notification of pointer location change. The arguments
    /// surface_x and surface_y are the location relative to the
    /// focused surface.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Motion {
        #[allow(clippy::doc_lazy_continuation)]
        /// Timestamp with millisecond granularity.
        pub time: u32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Surface-local x coordinate.
        pub surface_x: ::cosplay_codec::Fixed,
        #[allow(clippy::doc_lazy_continuation)]
        /// Surface-local y coordinate.
        pub surface_y: ::cosplay_codec::Fixed,
    }
    impl ::cosplay_codec::Message for Motion {
        type Interface = WlPointer;
        const OP_CODE: u16 = 2u16;
        const NAME: &str = "motion";
    }
    impl ::cosplay_codec::EncodeMessage for Motion {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.time, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.surface_x, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.surface_y, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for Motion {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                time: ::cosplay_codec::ParseArgument::parse(_bag)?,
                surface_x: ::cosplay_codec::ParseArgument::parse(_bag)?,
                surface_y: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Pointer button event.
    ///
    /// Mouse button click and release notifications.
    ///
    /// The location of the click is given by the last motion, warp or
    /// enter event.
    /// The time argument is a timestamp with millisecond
    /// granularity, with an undefined base.
    ///
    /// The button is a button code as defined in the Linux kernel's
    /// linux/input-event-codes.h header file, e.g. BTN_LEFT.
    ///
    /// Any 16-bit button code value is reserved for future additions to the
    /// kernel's event code list. All other button codes above 0xFFFF are
    /// currently undefined but may be used in future versions of this
    /// protocol.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Button {
        #[allow(clippy::doc_lazy_continuation)]
        /// Serial number of the button event.
        pub serial: u32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Timestamp with millisecond granularity.
        pub time: u32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Button that produced the event.
        pub button: u32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Physical state of the button.
        pub state: ::cosplay_codec::EnumArg<ButtonState, u32>,
    }
    impl ::cosplay_codec::Message for Button {
        type Interface = WlPointer;
        const OP_CODE: u16 = 3u16;
        const NAME: &str = "button";
    }
    impl ::cosplay_codec::EncodeMessage for Button {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.serial, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.time, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.button, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.state, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for Button {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                serial: ::cosplay_codec::ParseArgument::parse(_bag)?,
                time: ::cosplay_codec::ParseArgument::parse(_bag)?,
                button: ::cosplay_codec::ParseArgument::parse(_bag)?,
                state: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Axis event.
    ///
    /// Scroll and other axis notifications.
    ///
    /// For scroll events (vertical and horizontal scroll axes), the
    /// value parameter is the length of a vector along the specified
    /// axis in a coordinate space identical to those of motion events,
    /// representing a relative movement along the specified axis.
    ///
    /// For devices that support movements non-parallel to axes multiple
    /// axis events will be emitted.
    ///
    /// When applicable, for example for touch pads, the server can
    /// choose to emit scroll events where the motion vector is
    /// equivalent to a motion event vector.
    ///
    /// When applicable, a client can transform its content relative to the
    /// scroll distance.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Axis {
        #[allow(clippy::doc_lazy_continuation)]
        /// Timestamp with millisecond granularity.
        pub time: u32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Axis type.
        pub axis: ::cosplay_codec::EnumArg<AxisDirection, u32>,
        #[allow(clippy::doc_lazy_continuation)]
        /// Length of vector in surface-local coordinate space.
        pub value: ::cosplay_codec::Fixed,
    }
    impl ::cosplay_codec::Message for Axis {
        type Interface = WlPointer;
        const OP_CODE: u16 = 4u16;
        const NAME: &str = "axis";
    }
    impl ::cosplay_codec::EncodeMessage for Axis {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.time, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.axis, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.value, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for Axis {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                time: ::cosplay_codec::ParseArgument::parse(_bag)?,
                axis: ::cosplay_codec::ParseArgument::parse(_bag)?,
                value: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// End of a pointer event sequence.
    ///
    /// Indicates the end of a set of events that logically belong together.
    /// A client is expected to accumulate the data in all events within the
    /// frame before proceeding.
    ///
    /// All wl_pointer events before a wl_pointer.frame event belong
    /// logically together. For example, in a diagonal scroll motion the
    /// compositor will send an optional wl_pointer.axis_source event, two
    /// wl_pointer.axis events (horizontal and vertical) and finally a
    /// wl_pointer.frame event. The client may use this information to
    /// calculate a diagonal vector for scrolling.
    ///
    /// When multiple wl_pointer.axis events occur within the same frame,
    /// the motion vector is the combined motion of all events.
    /// When a wl_pointer.axis and a wl_pointer.axis_stop event occur within
    /// the same frame, this indicates that axis movement in one axis has
    /// stopped but continues in the other axis.
    /// When multiple wl_pointer.axis_stop events occur within the same
    /// frame, this indicates that these axes stopped in the same instance.
    ///
    /// A wl_pointer.frame event is sent for every logical event group,
    /// even if the group only contains a single wl_pointer event.
    /// Specifically, a client may get a sequence: motion, frame, button,
    /// frame, axis, frame, axis_stop, frame.
    ///
    /// The wl_pointer.enter and wl_pointer.leave events are logical events
    /// generated by the compositor and not the hardware. These events are
    /// also grouped by a wl_pointer.frame. When a pointer moves from one
    /// surface to another, a compositor should group the
    /// wl_pointer.leave event within the same wl_pointer.frame.
    /// However, a client must not rely on wl_pointer.leave and
    /// wl_pointer.enter being in the same wl_pointer.frame.
    /// Compositor-specific policies may require the wl_pointer.leave and
    /// wl_pointer.enter event being split across multiple wl_pointer.frame
    /// groups.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Frame;
    impl ::cosplay_codec::Message for Frame {
        type Interface = WlPointer;
        const OP_CODE: u16 = 5u16;
        const NAME: &str = "frame";
    }
    impl ::cosplay_codec::EncodeMessage for Frame {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {}
    }
    impl ::cosplay_codec::DecodeMessage for Frame {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self)
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Axis source event.
    ///
    /// Source information for scroll and other axes.
    ///
    /// This event does not occur on its own. It is sent before a
    /// wl_pointer.frame event and carries the source information for
    /// all events within that frame.
    ///
    /// The source specifies how this event was generated. If the source is
    /// wl_pointer.axis_source.finger, a wl_pointer.axis_stop event will be
    /// sent when the user lifts the finger off the device.
    ///
    /// If the source is wl_pointer.axis_source.wheel,
    /// wl_pointer.axis_source.wheel_tilt or
    /// wl_pointer.axis_source.continuous, a wl_pointer.axis_stop event may
    /// or may not be sent. Whether a compositor sends an axis_stop event
    /// for these sources is hardware-specific and implementation-dependent;
    /// clients must not rely on receiving an axis_stop event for these
    /// scroll sources and should treat scroll sequences from these scroll
    /// sources as unterminated by default.
    ///
    /// This event is optional. If the source is unknown for a particular
    /// axis event sequence, no event is sent.
    /// Only one wl_pointer.axis_source event is permitted per frame.
    ///
    /// The order of wl_pointer.axis_discrete and wl_pointer.axis_source is
    /// not guaranteed.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct AxisSource {
        #[allow(clippy::doc_lazy_continuation)]
        /// Source of the axis event.
        pub axis_source: ::cosplay_codec::EnumArg<AxisSourceType, u32>,
    }
    impl ::cosplay_codec::Message for AxisSource {
        type Interface = WlPointer;
        const OP_CODE: u16 = 6u16;
        const NAME: &str = "axis_source";
    }
    impl ::cosplay_codec::EncodeMessage for AxisSource {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.axis_source, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for AxisSource {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                axis_source: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Axis stop event.
    ///
    /// Stop notification for scroll and other axes.
    ///
    /// For some wl_pointer.axis_source types, a wl_pointer.axis_stop event
    /// is sent to notify a client that the axis sequence has terminated.
    /// This enables the client to implement kinetic scrolling.
    /// See the wl_pointer.axis_source documentation for information on when
    /// this event may be generated.
    ///
    /// Any wl_pointer.axis events with the same axis_source after this
    /// event should be considered as the start of a new axis motion.
    ///
    /// The timestamp is to be interpreted identical to the timestamp in the
    /// wl_pointer.axis event. The timestamp value may be the same as a
    /// preceding wl_pointer.axis event.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct AxisStop {
        #[allow(clippy::doc_lazy_continuation)]
        /// Timestamp with millisecond granularity.
        pub time: u32,
        #[allow(clippy::doc_lazy_continuation)]
        /// The axis stopped with this event.
        pub axis: ::cosplay_codec::EnumArg<AxisDirection, u32>,
    }
    impl ::cosplay_codec::Message for AxisStop {
        type Interface = WlPointer;
        const OP_CODE: u16 = 7u16;
        const NAME: &str = "axis_stop";
    }
    impl ::cosplay_codec::EncodeMessage for AxisStop {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.time, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.axis, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for AxisStop {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                time: ::cosplay_codec::ParseArgument::parse(_bag)?,
                axis: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Axis click event.
    ///
    /// Discrete step information for scroll and other axes.
    ///
    /// This event carries the axis value of the wl_pointer.axis event in
    /// discrete steps (e.g. mouse wheel clicks).
    ///
    /// This event is deprecated with wl_pointer version 8 - this event is not
    /// sent to clients supporting version 8 or later.
    ///
    /// This event does not occur on its own, it is coupled with a
    /// wl_pointer.axis event that represents this axis value on a
    /// continuous scale. The protocol guarantees that each axis_discrete
    /// event is always followed by exactly one axis event with the same
    /// axis number within the same wl_pointer.frame. Note that the protocol
    /// allows for other events to occur between the axis_discrete and
    /// its coupled axis event, including other axis_discrete or axis
    /// events. A wl_pointer.frame must not contain more than one axis_discrete
    /// event per axis type.
    ///
    /// This event is optional; continuous scrolling devices
    /// like two-finger scrolling on touchpads do not have discrete
    /// steps and do not generate this event.
    ///
    /// The discrete value carries the directional information. e.g. a value
    /// of -2 is two steps towards the negative direction of this axis.
    ///
    /// The axis number is identical to the axis number in the associated
    /// axis event.
    ///
    /// The order of wl_pointer.axis_discrete and wl_pointer.axis_source is
    /// not guaranteed.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct AxisDiscrete {
        #[allow(clippy::doc_lazy_continuation)]
        /// Axis type.
        pub axis: ::cosplay_codec::EnumArg<AxisDirection, u32>,
        #[allow(clippy::doc_lazy_continuation)]
        /// Number of steps.
        pub discrete: i32,
    }
    impl ::cosplay_codec::Message for AxisDiscrete {
        type Interface = WlPointer;
        const OP_CODE: u16 = 8u16;
        const NAME: &str = "axis_discrete";
    }
    impl ::cosplay_codec::EncodeMessage for AxisDiscrete {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.axis, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.discrete, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for AxisDiscrete {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                axis: ::cosplay_codec::ParseArgument::parse(_bag)?,
                discrete: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Axis high-resolution scroll event.
    ///
    /// Discrete high-resolution scroll information.
    ///
    /// This event carries high-resolution wheel scroll information,
    /// with each multiple of 120 representing one logical scroll step
    /// (a wheel detent). For example, an axis_value120 of 30 is one quarter of
    /// a logical scroll step in the positive direction, a value120 of
    /// -240 are two logical scroll steps in the negative direction within the
    /// same hardware event.
    /// Clients that rely on discrete scrolling should accumulate the
    /// value120 to multiples of 120 before processing the event.
    ///
    /// The value120 must not be zero.
    ///
    /// This event replaces the wl_pointer.axis_discrete event in clients
    /// supporting wl_pointer version 8 or later.
    ///
    /// Where a wl_pointer.axis_source event occurs in the same
    /// wl_pointer.frame, the axis source applies to this event.
    ///
    /// The order of wl_pointer.axis_value120 and wl_pointer.axis_source is
    /// not guaranteed.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct AxisValue120 {
        #[allow(clippy::doc_lazy_continuation)]
        /// Axis type.
        pub axis: ::cosplay_codec::EnumArg<AxisDirection, u32>,
        #[allow(clippy::doc_lazy_continuation)]
        /// Scroll distance as fraction of 120.
        pub value120: i32,
    }
    impl ::cosplay_codec::Message for AxisValue120 {
        type Interface = WlPointer;
        const OP_CODE: u16 = 9u16;
        const NAME: &str = "axis_value120";
    }
    impl ::cosplay_codec::EncodeMessage for AxisValue120 {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.axis, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.value120, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for AxisValue120 {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                axis: ::cosplay_codec::ParseArgument::parse(_bag)?,
                value120: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Axis relative physical direction event.
    ///
    /// Relative directional information of the entity causing the axis
    /// motion.
    ///
    /// For a wl_pointer.axis event, the wl_pointer.axis_relative_direction
    /// event specifies the movement direction of the entity causing the
    /// wl_pointer.axis event. For example:
    /// - if a user's fingers on a touchpad move down and this
    /// causes a wl_pointer.axis vertical_scroll down event, the physical
    /// direction is 'identical'
    /// - if a user's fingers on a touchpad move down and this causes a
    /// wl_pointer.axis vertical_scroll up scroll up event ('natural
    /// scrolling'), the physical direction is 'inverted'.
    ///
    /// A client may use this information to adjust scroll motion of
    /// components. Specifically, enabling natural scrolling causes the
    /// content to change direction compared to traditional scrolling.
    /// Some widgets like volume control sliders should usually match the
    /// physical direction regardless of whether natural scrolling is
    /// active. This event enables clients to match the scroll direction of
    /// a widget to the physical direction.
    ///
    /// This event does not occur on its own, it is coupled with a
    /// wl_pointer.axis event that represents this axis value.
    /// The protocol guarantees that each axis_relative_direction event is
    /// always followed by exactly one axis event with the same
    /// axis number within the same wl_pointer.frame. Note that the protocol
    /// allows for other events to occur between the axis_relative_direction
    /// and its coupled axis event.
    ///
    /// The axis number is identical to the axis number in the associated
    /// axis event.
    ///
    /// The order of wl_pointer.axis_relative_direction,
    /// wl_pointer.axis_discrete and wl_pointer.axis_source is not
    /// guaranteed.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct AxisRelativeDirection {
        #[allow(clippy::doc_lazy_continuation)]
        /// Axis type.
        pub axis: ::cosplay_codec::EnumArg<AxisDirection, u32>,
        #[allow(clippy::doc_lazy_continuation)]
        /// Physical direction relative to axis motion.
        pub direction: ::cosplay_codec::EnumArg<AxisRelativeDirectionType, u32>,
    }
    impl ::cosplay_codec::Message for AxisRelativeDirection {
        type Interface = WlPointer;
        const OP_CODE: u16 = 10u16;
        const NAME: &str = "axis_relative_direction";
    }
    impl ::cosplay_codec::EncodeMessage for AxisRelativeDirection {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.axis, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.direction, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for AxisRelativeDirection {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                axis: ::cosplay_codec::ParseArgument::parse(_bag)?,
                direction: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Pointer warp event.
    ///
    /// Notification of pointer location change within a surface.
    ///
    /// This location change is not due to events on the input device,
    /// but because either the surface under the pointer was moved and
    /// thus the relative position of the pointer changed, or because
    /// the compositor changed the pointer position in response to an
    /// event like pointer confinement being exited.
    ///
    /// The arguments surface_x and surface_y are the location relative to
    /// the focused surface.
    ///
    /// This event must not occur in the same wl_pointer.frame as a
    /// wl_pointer.enter or wl_pointer.motion event.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Warp {
        #[allow(clippy::doc_lazy_continuation)]
        /// Surface-local x coordinate.
        pub surface_x: ::cosplay_codec::Fixed,
        #[allow(clippy::doc_lazy_continuation)]
        /// Surface-local y coordinate.
        pub surface_y: ::cosplay_codec::Fixed,
    }
    impl ::cosplay_codec::Message for Warp {
        type Interface = WlPointer;
        const OP_CODE: u16 = 11u16;
        const NAME: &str = "warp";
    }
    impl ::cosplay_codec::EncodeMessage for Warp {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.surface_x, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.surface_y, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for Warp {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                surface_x: ::cosplay_codec::ParseArgument::parse(_bag)?,
                surface_y: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[derive(Debug)]
    pub enum WlPointerEvent {
        Enter(Enter),
        Leave(Leave),
        Motion(Motion),
        Button(Button),
        Axis(Axis),
        Frame(Frame),
        AxisSource(AxisSource),
        AxisStop(AxisStop),
        AxisDiscrete(AxisDiscrete),
        AxisValue120(AxisValue120),
        AxisRelativeDirection(AxisRelativeDirection),
        Warp(Warp),
    }
    impl ::cosplay_codec::Inbound<::cosplay_codec::Event> for WlPointer {
        type Enum = WlPointerEvent;
        fn from_opaque(
            message: ::cosplay_codec::OpaqueMessage,
        ) -> Result<Self::Enum, ::cosplay_codec::IntoInboundError> {
            #[allow(clippy::match_single_binding)]
            match message.opcode() {
                <Enter as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlPointerEvent::Enter)
                        .map_err(::cosplay_codec::IntoInboundError::from_decode::<Enter>)
                }
                <Leave as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlPointerEvent::Leave)
                        .map_err(::cosplay_codec::IntoInboundError::from_decode::<Leave>)
                }
                <Motion as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlPointerEvent::Motion)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<Motion>,
                        )
                }
                <Button as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlPointerEvent::Button)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<Button>,
                        )
                }
                <Axis as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlPointerEvent::Axis)
                        .map_err(::cosplay_codec::IntoInboundError::from_decode::<Axis>)
                }
                <Frame as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlPointerEvent::Frame)
                        .map_err(::cosplay_codec::IntoInboundError::from_decode::<Frame>)
                }
                <AxisSource as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlPointerEvent::AxisSource)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<AxisSource>,
                        )
                }
                <AxisStop as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlPointerEvent::AxisStop)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<AxisStop>,
                        )
                }
                <AxisDiscrete as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlPointerEvent::AxisDiscrete)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<
                                AxisDiscrete,
                            >,
                        )
                }
                <AxisValue120 as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlPointerEvent::AxisValue120)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<
                                AxisValue120,
                            >,
                        )
                }
                <AxisRelativeDirection as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlPointerEvent::AxisRelativeDirection)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<
                                AxisRelativeDirection,
                            >,
                        )
                }
                <Warp as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlPointerEvent::Warp)
                        .map_err(::cosplay_codec::IntoInboundError::from_decode::<Warp>)
                }
                _ => Err(::cosplay_codec::IntoInboundError::UnknownOpcode(message)),
            }
        }
    }
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum Error {
        #[allow(clippy::doc_lazy_continuation)]
        /// Given wl_surface has another role.
        Role,
        /// Fallback variant for undocumented entry values.
        ///
        /// Stored as an i64 to accommodate for both i32 and u32 reprs.
        Other(i64),
    }
    impl ::cosplay_codec::Enumeration<u32> for Error {
        fn from_repr(repr: u32) -> Self {
            #[allow(clippy::match_single_binding)]
            match repr {
                0 => Error::Role,
                other => Error::Other(other as i64),
            }
        }
        fn to_repr(&self) -> u32 {
            match self {
                Error::Role => 0,
                Error::Other(other) => *other as u32,
            }
        }
    }
    impl ::cosplay_codec::Enumeration<i32> for Error {
        fn from_repr(repr: i32) -> Self {
            #[allow(clippy::match_single_binding)]
            match repr {
                0 => Error::Role,
                other => Error::Other(other as i64),
            }
        }
        fn to_repr(&self) -> i32 {
            match self {
                Error::Role => 0,
                Error::Other(other) => *other as i32,
            }
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Physical button state.
    ///
    /// Describes the physical state of a button that produced the button
    /// event.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum ButtonState {
        #[allow(clippy::doc_lazy_continuation)]
        /// The button is not pressed.
        Released,
        #[allow(clippy::doc_lazy_continuation)]
        /// The button is pressed.
        Pressed,
        /// Fallback variant for undocumented entry values.
        ///
        /// Stored as an i64 to accommodate for both i32 and u32 reprs.
        Other(i64),
    }
    impl ::cosplay_codec::Enumeration<u32> for ButtonState {
        fn from_repr(repr: u32) -> Self {
            #[allow(clippy::match_single_binding)]
            match repr {
                0 => ButtonState::Released,
                1 => ButtonState::Pressed,
                other => ButtonState::Other(other as i64),
            }
        }
        fn to_repr(&self) -> u32 {
            match self {
                ButtonState::Released => 0,
                ButtonState::Pressed => 1,
                ButtonState::Other(other) => *other as u32,
            }
        }
    }
    impl ::cosplay_codec::Enumeration<i32> for ButtonState {
        fn from_repr(repr: i32) -> Self {
            #[allow(clippy::match_single_binding)]
            match repr {
                0 => ButtonState::Released,
                1 => ButtonState::Pressed,
                other => ButtonState::Other(other as i64),
            }
        }
        fn to_repr(&self) -> i32 {
            match self {
                ButtonState::Released => 0,
                ButtonState::Pressed => 1,
                ButtonState::Other(other) => *other as i32,
            }
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Axis types.
    ///
    /// Describes the axis types of scroll events.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum AxisDirection {
        #[allow(clippy::doc_lazy_continuation)]
        /// Vertical axis.
        VerticalScroll,
        #[allow(clippy::doc_lazy_continuation)]
        /// Horizontal axis.
        HorizontalScroll,
        /// Fallback variant for undocumented entry values.
        ///
        /// Stored as an i64 to accommodate for both i32 and u32 reprs.
        Other(i64),
    }
    impl ::cosplay_codec::Enumeration<u32> for AxisDirection {
        fn from_repr(repr: u32) -> Self {
            #[allow(clippy::match_single_binding)]
            match repr {
                0 => AxisDirection::VerticalScroll,
                1 => AxisDirection::HorizontalScroll,
                other => AxisDirection::Other(other as i64),
            }
        }
        fn to_repr(&self) -> u32 {
            match self {
                AxisDirection::VerticalScroll => 0,
                AxisDirection::HorizontalScroll => 1,
                AxisDirection::Other(other) => *other as u32,
            }
        }
    }
    impl ::cosplay_codec::Enumeration<i32> for AxisDirection {
        fn from_repr(repr: i32) -> Self {
            #[allow(clippy::match_single_binding)]
            match repr {
                0 => AxisDirection::VerticalScroll,
                1 => AxisDirection::HorizontalScroll,
                other => AxisDirection::Other(other as i64),
            }
        }
        fn to_repr(&self) -> i32 {
            match self {
                AxisDirection::VerticalScroll => 0,
                AxisDirection::HorizontalScroll => 1,
                AxisDirection::Other(other) => *other as i32,
            }
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Axis source types.
    ///
    /// Describes the source types for axis events. This indicates to the
    /// client how an axis event was physically generated; a client may
    /// adjust the user interface accordingly. For example, scroll events
    /// from a "finger" source may be in a smooth coordinate space with
    /// kinetic scrolling whereas a "wheel" source may be in discrete steps
    /// of a number of lines.
    ///
    /// The "continuous" axis source is a device generating events in a
    /// continuous coordinate space, but using something other than a
    /// finger. One example for this source is button-based scrolling where
    /// the vertical motion of a device is converted to scroll events while
    /// a button is held down.
    ///
    /// The "wheel tilt" axis source indicates that the actual device is a
    /// wheel but the scroll event is not caused by a rotation but a
    /// (usually sideways) tilt of the wheel.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum AxisSourceType {
        #[allow(clippy::doc_lazy_continuation)]
        /// A physical wheel rotation.
        Wheel,
        #[allow(clippy::doc_lazy_continuation)]
        /// Finger on a touch surface.
        Finger,
        #[allow(clippy::doc_lazy_continuation)]
        /// Continuous coordinate space.
        Continuous,
        #[allow(clippy::doc_lazy_continuation)]
        /// A physical wheel tilt.
        WheelTilt,
        /// Fallback variant for undocumented entry values.
        ///
        /// Stored as an i64 to accommodate for both i32 and u32 reprs.
        Other(i64),
    }
    impl ::cosplay_codec::Enumeration<u32> for AxisSourceType {
        fn from_repr(repr: u32) -> Self {
            #[allow(clippy::match_single_binding)]
            match repr {
                0 => AxisSourceType::Wheel,
                1 => AxisSourceType::Finger,
                2 => AxisSourceType::Continuous,
                3 => AxisSourceType::WheelTilt,
                other => AxisSourceType::Other(other as i64),
            }
        }
        fn to_repr(&self) -> u32 {
            match self {
                AxisSourceType::Wheel => 0,
                AxisSourceType::Finger => 1,
                AxisSourceType::Continuous => 2,
                AxisSourceType::WheelTilt => 3,
                AxisSourceType::Other(other) => *other as u32,
            }
        }
    }
    impl ::cosplay_codec::Enumeration<i32> for AxisSourceType {
        fn from_repr(repr: i32) -> Self {
            #[allow(clippy::match_single_binding)]
            match repr {
                0 => AxisSourceType::Wheel,
                1 => AxisSourceType::Finger,
                2 => AxisSourceType::Continuous,
                3 => AxisSourceType::WheelTilt,
                other => AxisSourceType::Other(other as i64),
            }
        }
        fn to_repr(&self) -> i32 {
            match self {
                AxisSourceType::Wheel => 0,
                AxisSourceType::Finger => 1,
                AxisSourceType::Continuous => 2,
                AxisSourceType::WheelTilt => 3,
                AxisSourceType::Other(other) => *other as i32,
            }
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Axis relative direction.
    ///
    /// This specifies the direction of the physical motion that caused a
    /// wl_pointer.axis event, relative to the wl_pointer.axis direction.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum AxisRelativeDirectionType {
        #[allow(clippy::doc_lazy_continuation)]
        /// Physical motion matches axis direction.
        Identical,
        #[allow(clippy::doc_lazy_continuation)]
        /// Physical motion is the inverse of the axis direction.
        Inverted,
        /// Fallback variant for undocumented entry values.
        ///
        /// Stored as an i64 to accommodate for both i32 and u32 reprs.
        Other(i64),
    }
    impl ::cosplay_codec::Enumeration<u32> for AxisRelativeDirectionType {
        fn from_repr(repr: u32) -> Self {
            #[allow(clippy::match_single_binding)]
            match repr {
                0 => AxisRelativeDirectionType::Identical,
                1 => AxisRelativeDirectionType::Inverted,
                other => AxisRelativeDirectionType::Other(other as i64),
            }
        }
        fn to_repr(&self) -> u32 {
            match self {
                AxisRelativeDirectionType::Identical => 0,
                AxisRelativeDirectionType::Inverted => 1,
                AxisRelativeDirectionType::Other(other) => *other as u32,
            }
        }
    }
    impl ::cosplay_codec::Enumeration<i32> for AxisRelativeDirectionType {
        fn from_repr(repr: i32) -> Self {
            #[allow(clippy::match_single_binding)]
            match repr {
                0 => AxisRelativeDirectionType::Identical,
                1 => AxisRelativeDirectionType::Inverted,
                other => AxisRelativeDirectionType::Other(other as i64),
            }
        }
        fn to_repr(&self) -> i32 {
            match self {
                AxisRelativeDirectionType::Identical => 0,
                AxisRelativeDirectionType::Inverted => 1,
                AxisRelativeDirectionType::Other(other) => *other as i32,
            }
        }
    }
}
pub mod wl_keyboard {
    #[allow(clippy::doc_lazy_continuation)]
    /// Keyboard input device.
    ///
    /// The wl_keyboard interface represents one or more keyboards
    /// associated with a seat.
    ///
    /// Each wl_keyboard has the following logical state:
    ///
    /// - an active surface (possibly null),
    /// - the keys currently logically down,
    /// - the active modifiers,
    /// - the active group.
    ///
    /// By default, the active surface is null, the keys currently logically down
    /// are empty, the active modifiers and the active group are 0.
    pub struct WlKeyboard;
    impl ::cosplay_codec::Interface for WlKeyboard {
        const NAME: &str = "wl_keyboard";
        const VERSION: u32 = 11u32;
        const FROZEN: bool = false;
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Release the keyboard object.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Release;
    impl ::cosplay_codec::Message for Release {
        type Interface = WlKeyboard;
        const OP_CODE: u16 = 0u16;
        const NAME: &str = "release";
    }
    impl ::cosplay_codec::EncodeMessage for Release {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {}
    }
    impl ::cosplay_codec::DecodeMessage for Release {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self)
        }
    }
    impl ::cosplay_codec::ReleaseRequest for WlKeyboard {
        type Message = Release;
        fn message() -> Self::Message {
            Release
        }
    }
    #[derive(Debug)]
    pub enum WlKeyboardRequest {
        Release(Release),
    }
    impl ::cosplay_codec::Inbound<::cosplay_codec::Request> for WlKeyboard {
        type Enum = WlKeyboardRequest;
        fn from_opaque(
            message: ::cosplay_codec::OpaqueMessage,
        ) -> Result<Self::Enum, ::cosplay_codec::IntoInboundError> {
            #[allow(clippy::match_single_binding)]
            match message.opcode() {
                <Release as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlKeyboardRequest::Release)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<Release>,
                        )
                }
                _ => Err(::cosplay_codec::IntoInboundError::UnknownOpcode(message)),
            }
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Keyboard mapping.
    ///
    /// This event provides a file descriptor to the client which can be
    /// memory-mapped in read-only mode to provide a keyboard mapping
    /// description.
    ///
    /// From version 7 onwards, the fd must be mapped with MAP_PRIVATE by
    /// the recipient, as MAP_SHARED may fail.
    #[derive(Debug)]
    pub struct Keymap {
        #[allow(clippy::doc_lazy_continuation)]
        /// Keymap format.
        pub format: ::cosplay_codec::EnumArg<KeymapFormat, u32>,
        #[allow(clippy::doc_lazy_continuation)]
        /// Keymap file descriptor.
        pub fd: ::std::sync::Arc<::std::os::fd::OwnedFd>,
        #[allow(clippy::doc_lazy_continuation)]
        /// Keymap size, in bytes.
        pub size: u32,
    }
    impl ::cosplay_codec::Message for Keymap {
        type Interface = WlKeyboard;
        const OP_CODE: u16 = 0u16;
        const NAME: &str = "keymap";
    }
    impl ::cosplay_codec::EncodeMessage for Keymap {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.format, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.fd, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.size, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for Keymap {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                format: ::cosplay_codec::ParseArgument::parse(_bag)?,
                fd: ::cosplay_codec::ParseArgument::parse(_bag)?,
                size: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Enter event.
    ///
    /// Notification that this seat's keyboard focus is on a certain
    /// surface.
    ///
    /// The compositor must send the wl_keyboard.modifiers event after this
    /// event.
    ///
    /// In the wl_keyboard logical state, this event sets the active surface to
    /// the surface argument and the keys currently logically down to the keys
    /// in the keys argument. The compositor must not send this event if the
    /// wl_keyboard already had an active surface immediately before this event.
    ///
    /// Clients should not use the list of pressed keys to emulate key-press
    /// events. The order of keys in the list is unspecified.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Enter {
        #[allow(clippy::doc_lazy_continuation)]
        /// Serial number of the enter event.
        pub serial: u32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Surface gaining keyboard focus.
        pub surface: ::cosplay_codec::ObjectId<crate::wl_surface::WlSurface>,
        #[allow(clippy::doc_lazy_continuation)]
        /// The keys currently logically down.
        pub keys: ::std::vec::Vec<u8>,
    }
    impl ::cosplay_codec::Message for Enter {
        type Interface = WlKeyboard;
        const OP_CODE: u16 = 1u16;
        const NAME: &str = "enter";
    }
    impl ::cosplay_codec::EncodeMessage for Enter {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.serial, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.surface, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.keys, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for Enter {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                serial: ::cosplay_codec::ParseArgument::parse(_bag)?,
                surface: ::cosplay_codec::ParseArgument::parse(_bag)?,
                keys: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Leave event.
    ///
    /// Notification that this seat's keyboard focus is no longer on
    /// a certain surface.
    ///
    /// The leave notification is sent before the enter notification
    /// for the new focus.
    ///
    /// In the wl_keyboard logical state, this event resets all values to their
    /// defaults. The compositor must not send this event if the active surface
    /// of the wl_keyboard was not equal to the surface argument immediately
    /// before this event.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Leave {
        #[allow(clippy::doc_lazy_continuation)]
        /// Serial number of the leave event.
        pub serial: u32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Surface that lost keyboard focus.
        pub surface: ::cosplay_codec::ObjectId<crate::wl_surface::WlSurface>,
    }
    impl ::cosplay_codec::Message for Leave {
        type Interface = WlKeyboard;
        const OP_CODE: u16 = 2u16;
        const NAME: &str = "leave";
    }
    impl ::cosplay_codec::EncodeMessage for Leave {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.serial, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.surface, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for Leave {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                serial: ::cosplay_codec::ParseArgument::parse(_bag)?,
                surface: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Key event.
    ///
    /// A key was pressed or released.
    /// The time argument is a timestamp with millisecond
    /// granularity, with an undefined base.
    ///
    /// The key is a platform-specific key code that can be interpreted
    /// by feeding it to the keyboard mapping (see the keymap event).
    ///
    /// If this event produces a change in modifiers, then the resulting
    /// wl_keyboard.modifiers event must be sent after this event.
    ///
    /// In the wl_keyboard logical state, this event adds the key to the keys
    /// currently logically down (if the state argument is pressed) or removes
    /// the key from the keys currently logically down (if the state argument is
    /// released). The compositor must not send this event if the wl_keyboard
    /// did not have an active surface immediately before this event. The
    /// compositor must not send this event if state is pressed (resp. released)
    /// and the key was already logically down (resp. was not logically down)
    /// immediately before this event.
    ///
    /// Since version 10, compositors may send key events with the "repeated"
    /// key state when a wl_keyboard.repeat_info event with a rate argument of
    /// 0 has been received. This allows the compositor to take over the
    /// responsibility of key repetition.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Key {
        #[allow(clippy::doc_lazy_continuation)]
        /// Serial number of the key event.
        pub serial: u32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Timestamp with millisecond granularity.
        pub time: u32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Key that produced the event.
        pub key: u32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Physical state of the key.
        pub state: ::cosplay_codec::EnumArg<KeyState, u32>,
    }
    impl ::cosplay_codec::Message for Key {
        type Interface = WlKeyboard;
        const OP_CODE: u16 = 3u16;
        const NAME: &str = "key";
    }
    impl ::cosplay_codec::EncodeMessage for Key {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.serial, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.time, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.key, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.state, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for Key {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                serial: ::cosplay_codec::ParseArgument::parse(_bag)?,
                time: ::cosplay_codec::ParseArgument::parse(_bag)?,
                key: ::cosplay_codec::ParseArgument::parse(_bag)?,
                state: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Modifier and group state.
    ///
    /// Notifies clients that the modifier and/or group state has
    /// changed, and it should update its local state.
    ///
    /// The compositor may send this event without a surface of the client
    /// having keyboard focus, for example to tie modifier information to
    /// pointer focus instead. If a modifier event with pressed modifiers is sent
    /// without a prior enter event, the client can assume the modifier state is
    /// valid until it receives the next wl_keyboard.modifiers event. In order to
    /// reset the modifier state again, the compositor can send a
    /// wl_keyboard.modifiers event with no pressed modifiers.
    ///
    /// In the wl_keyboard logical state, this event updates the modifiers and
    /// group.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Modifiers {
        #[allow(clippy::doc_lazy_continuation)]
        /// Serial number of the modifiers event.
        pub serial: u32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Depressed modifiers.
        pub mods_depressed: u32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Latched modifiers.
        pub mods_latched: u32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Locked modifiers.
        pub mods_locked: u32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Keyboard layout.
        pub group: u32,
    }
    impl ::cosplay_codec::Message for Modifiers {
        type Interface = WlKeyboard;
        const OP_CODE: u16 = 4u16;
        const NAME: &str = "modifiers";
    }
    impl ::cosplay_codec::EncodeMessage for Modifiers {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.serial, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.mods_depressed, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.mods_latched, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.mods_locked, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.group, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for Modifiers {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                serial: ::cosplay_codec::ParseArgument::parse(_bag)?,
                mods_depressed: ::cosplay_codec::ParseArgument::parse(_bag)?,
                mods_latched: ::cosplay_codec::ParseArgument::parse(_bag)?,
                mods_locked: ::cosplay_codec::ParseArgument::parse(_bag)?,
                group: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Repeat rate and delay.
    ///
    /// Informs the client about the keyboard's repeat rate and delay.
    ///
    /// This event is sent as soon as the wl_keyboard object has been created,
    /// and is guaranteed to be received by the client before any key press
    /// event.
    ///
    /// Negative values for either rate or delay are illegal. A rate of zero
    /// will disable any repeating (regardless of the value of delay).
    ///
    /// This event can be sent later on as well with a new value if necessary,
    /// so clients should continue listening for the event past the creation
    /// of wl_keyboard.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct RepeatInfo {
        #[allow(clippy::doc_lazy_continuation)]
        /// The rate of repeating keys in characters per second.
        pub rate: i32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Delay in milliseconds since key down until repeating starts.
        pub delay: i32,
    }
    impl ::cosplay_codec::Message for RepeatInfo {
        type Interface = WlKeyboard;
        const OP_CODE: u16 = 5u16;
        const NAME: &str = "repeat_info";
    }
    impl ::cosplay_codec::EncodeMessage for RepeatInfo {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.rate, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.delay, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for RepeatInfo {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                rate: ::cosplay_codec::ParseArgument::parse(_bag)?,
                delay: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[derive(Debug)]
    pub enum WlKeyboardEvent {
        Keymap(Keymap),
        Enter(Enter),
        Leave(Leave),
        Key(Key),
        Modifiers(Modifiers),
        RepeatInfo(RepeatInfo),
    }
    impl ::cosplay_codec::Inbound<::cosplay_codec::Event> for WlKeyboard {
        type Enum = WlKeyboardEvent;
        fn from_opaque(
            message: ::cosplay_codec::OpaqueMessage,
        ) -> Result<Self::Enum, ::cosplay_codec::IntoInboundError> {
            #[allow(clippy::match_single_binding)]
            match message.opcode() {
                <Keymap as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlKeyboardEvent::Keymap)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<Keymap>,
                        )
                }
                <Enter as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlKeyboardEvent::Enter)
                        .map_err(::cosplay_codec::IntoInboundError::from_decode::<Enter>)
                }
                <Leave as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlKeyboardEvent::Leave)
                        .map_err(::cosplay_codec::IntoInboundError::from_decode::<Leave>)
                }
                <Key as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlKeyboardEvent::Key)
                        .map_err(::cosplay_codec::IntoInboundError::from_decode::<Key>)
                }
                <Modifiers as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlKeyboardEvent::Modifiers)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<Modifiers>,
                        )
                }
                <RepeatInfo as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlKeyboardEvent::RepeatInfo)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<RepeatInfo>,
                        )
                }
                _ => Err(::cosplay_codec::IntoInboundError::UnknownOpcode(message)),
            }
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Keyboard mapping format.
    ///
    /// This specifies the format of the keymap provided to the
    /// client with the wl_keyboard.keymap event.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum KeymapFormat {
        #[allow(clippy::doc_lazy_continuation)]
        /// No keymap; client must understand how to interpret the raw keycode.
        NoKeymap,
        #[allow(clippy::doc_lazy_continuation)]
        /// Libxkbcommon compatible, null-terminated string; to determine the xkb keycode, clients must add 8 to the key event keycode.
        XkbV1,
        /// Fallback variant for undocumented entry values.
        ///
        /// Stored as an i64 to accommodate for both i32 and u32 reprs.
        Other(i64),
    }
    impl ::cosplay_codec::Enumeration<u32> for KeymapFormat {
        fn from_repr(repr: u32) -> Self {
            #[allow(clippy::match_single_binding)]
            match repr {
                0 => KeymapFormat::NoKeymap,
                1 => KeymapFormat::XkbV1,
                other => KeymapFormat::Other(other as i64),
            }
        }
        fn to_repr(&self) -> u32 {
            match self {
                KeymapFormat::NoKeymap => 0,
                KeymapFormat::XkbV1 => 1,
                KeymapFormat::Other(other) => *other as u32,
            }
        }
    }
    impl ::cosplay_codec::Enumeration<i32> for KeymapFormat {
        fn from_repr(repr: i32) -> Self {
            #[allow(clippy::match_single_binding)]
            match repr {
                0 => KeymapFormat::NoKeymap,
                1 => KeymapFormat::XkbV1,
                other => KeymapFormat::Other(other as i64),
            }
        }
        fn to_repr(&self) -> i32 {
            match self {
                KeymapFormat::NoKeymap => 0,
                KeymapFormat::XkbV1 => 1,
                KeymapFormat::Other(other) => *other as i32,
            }
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Physical key state.
    ///
    /// Describes the physical state of a key that produced the key event.
    ///
    /// Since version 10, the key can be in a "repeated" pseudo-state which
    /// means the same as "pressed", but is used to signal repetition in the
    /// key event.
    ///
    /// The key may only enter the repeated state after entering the pressed
    /// state and before entering the released state. This event may be
    /// generated multiple times while the key is down.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum KeyState {
        #[allow(clippy::doc_lazy_continuation)]
        /// Key is not pressed.
        Released,
        #[allow(clippy::doc_lazy_continuation)]
        /// Key is pressed.
        Pressed,
        #[allow(clippy::doc_lazy_continuation)]
        /// Key was repeated.
        Repeated,
        /// Fallback variant for undocumented entry values.
        ///
        /// Stored as an i64 to accommodate for both i32 and u32 reprs.
        Other(i64),
    }
    impl ::cosplay_codec::Enumeration<u32> for KeyState {
        fn from_repr(repr: u32) -> Self {
            #[allow(clippy::match_single_binding)]
            match repr {
                0 => KeyState::Released,
                1 => KeyState::Pressed,
                2 => KeyState::Repeated,
                other => KeyState::Other(other as i64),
            }
        }
        fn to_repr(&self) -> u32 {
            match self {
                KeyState::Released => 0,
                KeyState::Pressed => 1,
                KeyState::Repeated => 2,
                KeyState::Other(other) => *other as u32,
            }
        }
    }
    impl ::cosplay_codec::Enumeration<i32> for KeyState {
        fn from_repr(repr: i32) -> Self {
            #[allow(clippy::match_single_binding)]
            match repr {
                0 => KeyState::Released,
                1 => KeyState::Pressed,
                2 => KeyState::Repeated,
                other => KeyState::Other(other as i64),
            }
        }
        fn to_repr(&self) -> i32 {
            match self {
                KeyState::Released => 0,
                KeyState::Pressed => 1,
                KeyState::Repeated => 2,
                KeyState::Other(other) => *other as i32,
            }
        }
    }
}
pub mod wl_touch {
    #[allow(clippy::doc_lazy_continuation)]
    /// Touchscreen input device.
    ///
    /// The wl_touch interface represents a touchscreen
    /// associated with a seat.
    ///
    /// Touch interactions can consist of one or more contacts.
    /// For each contact, a series of events is generated, starting
    /// with a down event, followed by zero or more motion events,
    /// and ending with an up event. Events relating to the same
    /// contact point can be identified by the ID of the sequence.
    pub struct WlTouch;
    impl ::cosplay_codec::Interface for WlTouch {
        const NAME: &str = "wl_touch";
        const VERSION: u32 = 11u32;
        const FROZEN: bool = false;
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Release the touch object.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Release;
    impl ::cosplay_codec::Message for Release {
        type Interface = WlTouch;
        const OP_CODE: u16 = 0u16;
        const NAME: &str = "release";
    }
    impl ::cosplay_codec::EncodeMessage for Release {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {}
    }
    impl ::cosplay_codec::DecodeMessage for Release {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self)
        }
    }
    impl ::cosplay_codec::ReleaseRequest for WlTouch {
        type Message = Release;
        fn message() -> Self::Message {
            Release
        }
    }
    #[derive(Debug)]
    pub enum WlTouchRequest {
        Release(Release),
    }
    impl ::cosplay_codec::Inbound<::cosplay_codec::Request> for WlTouch {
        type Enum = WlTouchRequest;
        fn from_opaque(
            message: ::cosplay_codec::OpaqueMessage,
        ) -> Result<Self::Enum, ::cosplay_codec::IntoInboundError> {
            #[allow(clippy::match_single_binding)]
            match message.opcode() {
                <Release as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlTouchRequest::Release)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<Release>,
                        )
                }
                _ => Err(::cosplay_codec::IntoInboundError::UnknownOpcode(message)),
            }
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Touch down event and beginning of a touch sequence.
    ///
    /// A new touch point has appeared on the surface. This touch point is
    /// assigned a unique ID. Future events from this touch point reference
    /// this ID. The ID ceases to be valid after a touch up event and may be
    /// reused in the future.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Down {
        #[allow(clippy::doc_lazy_continuation)]
        /// Serial number of the touch down event.
        pub serial: u32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Timestamp with millisecond granularity.
        pub time: u32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Surface touched.
        pub surface: ::cosplay_codec::ObjectId<crate::wl_surface::WlSurface>,
        #[allow(clippy::doc_lazy_continuation)]
        /// The unique ID of this touch point.
        pub id: i32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Surface-local x coordinate.
        pub x: ::cosplay_codec::Fixed,
        #[allow(clippy::doc_lazy_continuation)]
        /// Surface-local y coordinate.
        pub y: ::cosplay_codec::Fixed,
    }
    impl ::cosplay_codec::Message for Down {
        type Interface = WlTouch;
        const OP_CODE: u16 = 0u16;
        const NAME: &str = "down";
    }
    impl ::cosplay_codec::EncodeMessage for Down {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.serial, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.time, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.surface, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.id, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.x, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.y, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for Down {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                serial: ::cosplay_codec::ParseArgument::parse(_bag)?,
                time: ::cosplay_codec::ParseArgument::parse(_bag)?,
                surface: ::cosplay_codec::ParseArgument::parse(_bag)?,
                id: ::cosplay_codec::ParseArgument::parse(_bag)?,
                x: ::cosplay_codec::ParseArgument::parse(_bag)?,
                y: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// End of a touch event sequence.
    ///
    /// The touch point has disappeared. No further events will be sent for
    /// this touch point and the touch point's ID is released and may be
    /// reused in a future touch down event.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Up {
        #[allow(clippy::doc_lazy_continuation)]
        /// Serial number of the touch up event.
        pub serial: u32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Timestamp with millisecond granularity.
        pub time: u32,
        #[allow(clippy::doc_lazy_continuation)]
        /// The unique ID of this touch point.
        pub id: i32,
    }
    impl ::cosplay_codec::Message for Up {
        type Interface = WlTouch;
        const OP_CODE: u16 = 1u16;
        const NAME: &str = "up";
    }
    impl ::cosplay_codec::EncodeMessage for Up {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.serial, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.time, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.id, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for Up {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                serial: ::cosplay_codec::ParseArgument::parse(_bag)?,
                time: ::cosplay_codec::ParseArgument::parse(_bag)?,
                id: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Update of touch point coordinates.
    ///
    /// A touch point has changed coordinates.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Motion {
        #[allow(clippy::doc_lazy_continuation)]
        /// Timestamp with millisecond granularity.
        pub time: u32,
        #[allow(clippy::doc_lazy_continuation)]
        /// The unique ID of this touch point.
        pub id: i32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Surface-local x coordinate.
        pub x: ::cosplay_codec::Fixed,
        #[allow(clippy::doc_lazy_continuation)]
        /// Surface-local y coordinate.
        pub y: ::cosplay_codec::Fixed,
    }
    impl ::cosplay_codec::Message for Motion {
        type Interface = WlTouch;
        const OP_CODE: u16 = 2u16;
        const NAME: &str = "motion";
    }
    impl ::cosplay_codec::EncodeMessage for Motion {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.time, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.id, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.x, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.y, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for Motion {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                time: ::cosplay_codec::ParseArgument::parse(_bag)?,
                id: ::cosplay_codec::ParseArgument::parse(_bag)?,
                x: ::cosplay_codec::ParseArgument::parse(_bag)?,
                y: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// End of touch frame event.
    ///
    /// Indicates the end of a set of events that logically belong together.
    /// A client is expected to accumulate the data in all events within the
    /// frame before proceeding.
    ///
    /// A wl_touch.frame terminates at least one event but otherwise no
    /// guarantee is provided about the set of events within a frame. A client
    /// must assume that any state not updated in a frame is unchanged from the
    /// previously known state.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Frame;
    impl ::cosplay_codec::Message for Frame {
        type Interface = WlTouch;
        const OP_CODE: u16 = 3u16;
        const NAME: &str = "frame";
    }
    impl ::cosplay_codec::EncodeMessage for Frame {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {}
    }
    impl ::cosplay_codec::DecodeMessage for Frame {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self)
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Touch session cancelled.
    ///
    /// Sent if the compositor decides the touch stream is a global
    /// gesture. No further events are sent to the clients from that
    /// particular gesture. Touch cancellation applies to all touch points
    /// currently active on this client's surface. The client is
    /// responsible for finalizing the touch points, future touch points on
    /// this surface may reuse the touch point ID.
    ///
    /// No frame event is required after the cancel event.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Cancel;
    impl ::cosplay_codec::Message for Cancel {
        type Interface = WlTouch;
        const OP_CODE: u16 = 4u16;
        const NAME: &str = "cancel";
    }
    impl ::cosplay_codec::EncodeMessage for Cancel {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {}
    }
    impl ::cosplay_codec::DecodeMessage for Cancel {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self)
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Update shape of touch point.
    ///
    /// Sent when a touchpoint has changed its shape.
    ///
    /// This event does not occur on its own. It is sent before a
    /// wl_touch.frame event and carries the new shape information for
    /// any previously reported, or new touch points of that frame.
    ///
    /// Other events describing the touch point such as wl_touch.down,
    /// wl_touch.motion or wl_touch.orientation may be sent within the
    /// same wl_touch.frame. A client should treat these events as a single
    /// logical touch point update. The order of wl_touch.shape,
    /// wl_touch.orientation and wl_touch.motion is not guaranteed.
    /// A wl_touch.down event is guaranteed to occur before the first
    /// wl_touch.shape event for this touch ID but both events may occur within
    /// the same wl_touch.frame.
    ///
    /// A touchpoint shape is approximated by an ellipse through the major and
    /// minor axis length. The major axis length describes the longer diameter
    /// of the ellipse, while the minor axis length describes the shorter
    /// diameter. Major and minor are orthogonal and both are specified in
    /// surface-local coordinates. The center of the ellipse is always at the
    /// touchpoint location as reported by wl_touch.down or wl_touch.motion.
    ///
    /// This event is only sent by the compositor if the touch device supports
    /// shape reports. The client has to make reasonable assumptions about the
    /// shape if it did not receive this event.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Shape {
        #[allow(clippy::doc_lazy_continuation)]
        /// The unique ID of this touch point.
        pub id: i32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Length of the major axis in surface-local coordinates.
        pub major: ::cosplay_codec::Fixed,
        #[allow(clippy::doc_lazy_continuation)]
        /// Length of the minor axis in surface-local coordinates.
        pub minor: ::cosplay_codec::Fixed,
    }
    impl ::cosplay_codec::Message for Shape {
        type Interface = WlTouch;
        const OP_CODE: u16 = 5u16;
        const NAME: &str = "shape";
    }
    impl ::cosplay_codec::EncodeMessage for Shape {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.id, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.major, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.minor, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for Shape {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                id: ::cosplay_codec::ParseArgument::parse(_bag)?,
                major: ::cosplay_codec::ParseArgument::parse(_bag)?,
                minor: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Update orientation of touch point.
    ///
    /// Sent when a touchpoint has changed its orientation.
    ///
    /// This event does not occur on its own. It is sent before a
    /// wl_touch.frame event and carries the new shape information for
    /// any previously reported, or new touch points of that frame.
    ///
    /// Other events describing the touch point such as wl_touch.down,
    /// wl_touch.motion or wl_touch.shape may be sent within the
    /// same wl_touch.frame. A client should treat these events as a single
    /// logical touch point update. The order of wl_touch.shape,
    /// wl_touch.orientation and wl_touch.motion is not guaranteed.
    /// A wl_touch.down event is guaranteed to occur before the first
    /// wl_touch.orientation event for this touch ID but both events may occur
    /// within the same wl_touch.frame.
    ///
    /// The orientation describes the clockwise angle of a touchpoint's major
    /// axis to the positive surface y-axis and is normalized to the -180 to
    /// +180 degree range. The granularity of orientation depends on the touch
    /// device, some devices only support binary rotation values between 0 and
    /// 90 degrees.
    ///
    /// This event is only sent by the compositor if the touch device supports
    /// orientation reports.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Orientation {
        #[allow(clippy::doc_lazy_continuation)]
        /// The unique ID of this touch point.
        pub id: i32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Angle between major axis and positive surface y-axis in degrees.
        pub orientation: ::cosplay_codec::Fixed,
    }
    impl ::cosplay_codec::Message for Orientation {
        type Interface = WlTouch;
        const OP_CODE: u16 = 6u16;
        const NAME: &str = "orientation";
    }
    impl ::cosplay_codec::EncodeMessage for Orientation {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.id, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.orientation, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for Orientation {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                id: ::cosplay_codec::ParseArgument::parse(_bag)?,
                orientation: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[derive(Debug)]
    pub enum WlTouchEvent {
        Down(Down),
        Up(Up),
        Motion(Motion),
        Frame(Frame),
        Cancel(Cancel),
        Shape(Shape),
        Orientation(Orientation),
    }
    impl ::cosplay_codec::Inbound<::cosplay_codec::Event> for WlTouch {
        type Enum = WlTouchEvent;
        fn from_opaque(
            message: ::cosplay_codec::OpaqueMessage,
        ) -> Result<Self::Enum, ::cosplay_codec::IntoInboundError> {
            #[allow(clippy::match_single_binding)]
            match message.opcode() {
                <Down as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlTouchEvent::Down)
                        .map_err(::cosplay_codec::IntoInboundError::from_decode::<Down>)
                }
                <Up as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlTouchEvent::Up)
                        .map_err(::cosplay_codec::IntoInboundError::from_decode::<Up>)
                }
                <Motion as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlTouchEvent::Motion)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<Motion>,
                        )
                }
                <Frame as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlTouchEvent::Frame)
                        .map_err(::cosplay_codec::IntoInboundError::from_decode::<Frame>)
                }
                <Cancel as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlTouchEvent::Cancel)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<Cancel>,
                        )
                }
                <Shape as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlTouchEvent::Shape)
                        .map_err(::cosplay_codec::IntoInboundError::from_decode::<Shape>)
                }
                <Orientation as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlTouchEvent::Orientation)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<Orientation>,
                        )
                }
                _ => Err(::cosplay_codec::IntoInboundError::UnknownOpcode(message)),
            }
        }
    }
}
pub mod wl_output {
    #[allow(clippy::doc_lazy_continuation)]
    /// Compositor output region.
    ///
    /// An output describes part of the compositor geometry.  The
    /// compositor works in the 'compositor coordinate system' and an
    /// output corresponds to a rectangular area in that space that is
    /// actually visible.  This typically corresponds to a monitor that
    /// displays part of the compositor space.  This object is published
    /// as global during start up, or when a monitor is hotplugged.
    pub struct WlOutput;
    impl ::cosplay_codec::Interface for WlOutput {
        const NAME: &str = "wl_output";
        const VERSION: u32 = 4u32;
        const FROZEN: bool = false;
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Release the output object.
    ///
    /// Using this request a client can tell the server that it is not going to
    /// use the output object anymore.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Release;
    impl ::cosplay_codec::Message for Release {
        type Interface = WlOutput;
        const OP_CODE: u16 = 0u16;
        const NAME: &str = "release";
    }
    impl ::cosplay_codec::EncodeMessage for Release {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {}
    }
    impl ::cosplay_codec::DecodeMessage for Release {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self)
        }
    }
    impl ::cosplay_codec::ReleaseRequest for WlOutput {
        type Message = Release;
        fn message() -> Self::Message {
            Release
        }
    }
    #[derive(Debug)]
    pub enum WlOutputRequest {
        Release(Release),
    }
    impl ::cosplay_codec::Inbound<::cosplay_codec::Request> for WlOutput {
        type Enum = WlOutputRequest;
        fn from_opaque(
            message: ::cosplay_codec::OpaqueMessage,
        ) -> Result<Self::Enum, ::cosplay_codec::IntoInboundError> {
            #[allow(clippy::match_single_binding)]
            match message.opcode() {
                <Release as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlOutputRequest::Release)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<Release>,
                        )
                }
                _ => Err(::cosplay_codec::IntoInboundError::UnknownOpcode(message)),
            }
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Properties of the output.
    ///
    /// The geometry event describes geometric properties of the output.
    /// The event is sent when binding to the output object and whenever
    /// any of the properties change.
    ///
    /// The physical size can be set to zero if it doesn't make sense for this
    /// output (e.g. for projectors or virtual outputs).
    ///
    /// The geometry event will be followed by a done event (starting from
    /// version 2).
    ///
    /// Clients should use wl_surface.preferred_buffer_transform instead of the
    /// transform advertised by this event to find the preferred buffer
    /// transform to use for a surface.
    ///
    /// Note: wl_output only advertises partial information about the output
    /// position and identification. Some compositors, for instance those not
    /// implementing a desktop-style output layout or those exposing virtual
    /// outputs, might fake this information. Instead of using x and y, clients
    /// should use xdg_output.logical_position. Instead of using make and model,
    /// clients should use name and description.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Geometry {
        #[allow(clippy::doc_lazy_continuation)]
        /// X position within the global compositor space.
        pub x: i32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Y position within the global compositor space.
        pub y: i32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Width in millimeters of the output.
        pub physical_width: i32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Height in millimeters of the output.
        pub physical_height: i32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Subpixel orientation of the output.
        pub subpixel: ::cosplay_codec::EnumArg<Subpixel, i32>,
        #[allow(clippy::doc_lazy_continuation)]
        /// Textual description of the manufacturer.
        pub make: ::std::string::String,
        #[allow(clippy::doc_lazy_continuation)]
        /// Textual description of the model.
        pub model: ::std::string::String,
        #[allow(clippy::doc_lazy_continuation)]
        /// Additional transformation applied to buffer contents during presentation.
        pub transform: ::cosplay_codec::EnumArg<Transform, i32>,
    }
    impl ::cosplay_codec::Message for Geometry {
        type Interface = WlOutput;
        const OP_CODE: u16 = 0u16;
        const NAME: &str = "geometry";
    }
    impl ::cosplay_codec::EncodeMessage for Geometry {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.x, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.y, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.physical_width, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.physical_height, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.subpixel, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.make, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.model, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.transform, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for Geometry {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                x: ::cosplay_codec::ParseArgument::parse(_bag)?,
                y: ::cosplay_codec::ParseArgument::parse(_bag)?,
                physical_width: ::cosplay_codec::ParseArgument::parse(_bag)?,
                physical_height: ::cosplay_codec::ParseArgument::parse(_bag)?,
                subpixel: ::cosplay_codec::ParseArgument::parse(_bag)?,
                make: ::cosplay_codec::ParseArgument::parse(_bag)?,
                model: ::cosplay_codec::ParseArgument::parse(_bag)?,
                transform: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Advertise available modes for the output.
    ///
    /// The mode event describes an available mode for the output.
    ///
    /// The event is sent when binding to the output object and there
    /// will always be one mode, the current mode.  The event is sent
    /// again if an output changes mode, for the mode that is now
    /// current.  In other words, the current mode is always the last
    /// mode that was received with the current flag set.
    ///
    /// Non-current modes are deprecated. A compositor can decide to only
    /// advertise the current mode and never send other modes. Clients
    /// should not rely on non-current modes.
    ///
    /// The size of a mode is given in physical hardware units of
    /// the output device. This is not necessarily the same as
    /// the output size in the global compositor space. For instance,
    /// the output may be scaled, as described in wl_output.scale,
    /// or transformed, as described in wl_output.transform. Clients
    /// willing to retrieve the output size in the global compositor
    /// space should use xdg_output.logical_size instead.
    ///
    /// The vertical refresh rate can be set to zero if it doesn't make
    /// sense for this output (e.g. for virtual outputs).
    ///
    /// The mode event will be followed by a done event (starting from
    /// version 2).
    ///
    /// Clients should not use the refresh rate to schedule frames. Instead,
    /// they should use the wl_surface.frame event or the presentation-time
    /// protocol.
    ///
    /// Note: this information is not always meaningful for all outputs. Some
    /// compositors, such as those exposing virtual outputs, might fake the
    /// refresh rate or the size.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Mode {
        #[allow(clippy::doc_lazy_continuation)]
        /// Bitfield of mode flags.
        pub flags: ::cosplay_codec::EnumArg<OutputMode, u32>,
        #[allow(clippy::doc_lazy_continuation)]
        /// Width of the mode in hardware units.
        pub width: i32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Height of the mode in hardware units.
        pub height: i32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Vertical refresh rate in mHz.
        pub refresh: i32,
    }
    impl ::cosplay_codec::Message for Mode {
        type Interface = WlOutput;
        const OP_CODE: u16 = 1u16;
        const NAME: &str = "mode";
    }
    impl ::cosplay_codec::EncodeMessage for Mode {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.flags, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.width, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.height, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.refresh, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for Mode {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                flags: ::cosplay_codec::ParseArgument::parse(_bag)?,
                width: ::cosplay_codec::ParseArgument::parse(_bag)?,
                height: ::cosplay_codec::ParseArgument::parse(_bag)?,
                refresh: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Sent all information about output.
    ///
    /// This event is sent after all other properties have been
    /// sent after binding to the output object and after any
    /// other property changes done after that. This allows
    /// changes to the output properties to be seen as
    /// atomic, even if they happen via multiple events.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Done;
    impl ::cosplay_codec::Message for Done {
        type Interface = WlOutput;
        const OP_CODE: u16 = 2u16;
        const NAME: &str = "done";
    }
    impl ::cosplay_codec::EncodeMessage for Done {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {}
    }
    impl ::cosplay_codec::DecodeMessage for Done {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self)
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Output scaling properties.
    ///
    /// This event contains scaling geometry information
    /// that is not in the geometry event. It may be sent after
    /// binding the output object or if the output scale changes
    /// later. The compositor will emit a non-zero, positive
    /// value for scale. If it is not sent, the client should
    /// assume a scale of 1.
    ///
    /// A scale larger than 1 means that the compositor will
    /// automatically scale surface buffers by this amount
    /// when rendering. This is used for very high resolution
    /// displays where applications rendering at the native
    /// resolution would be too small to be legible.
    ///
    /// Clients should use wl_surface.preferred_buffer_scale
    /// instead of this event to find the preferred buffer
    /// scale to use for a surface.
    ///
    /// The scale event will be followed by a done event.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Scale {
        #[allow(clippy::doc_lazy_continuation)]
        /// Scaling factor of output.
        pub factor: i32,
    }
    impl ::cosplay_codec::Message for Scale {
        type Interface = WlOutput;
        const OP_CODE: u16 = 3u16;
        const NAME: &str = "scale";
    }
    impl ::cosplay_codec::EncodeMessage for Scale {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.factor, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for Scale {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                factor: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Name of this output.
    ///
    /// Many compositors will assign user-friendly names to their outputs, show
    /// them to the user, allow the user to refer to an output, etc. The client
    /// may wish to know this name as well to offer the user similar behaviors.
    ///
    /// The name is a UTF-8 string with no convention defined for its contents.
    /// Each name is unique among all wl_output globals. The name is only
    /// guaranteed to be unique for the compositor instance.
    ///
    /// The same output name is used for all clients for a given wl_output
    /// global. Thus, the name can be shared across processes to refer to a
    /// specific wl_output global.
    ///
    /// The name is not guaranteed to be persistent across sessions, thus cannot
    /// be used to reliably identify an output in e.g. configuration files.
    ///
    /// Examples of names include 'HDMI-A-1', 'WL-1', 'X11-1', etc. However, do
    /// not assume that the name is a reflection of an underlying DRM connector,
    /// X11 connection, etc.
    ///
    /// The name event is sent after binding the output object. This event is
    /// only sent once per output object, and the name does not change over the
    /// lifetime of the wl_output global.
    ///
    /// Compositors may re-use the same output name if the wl_output global is
    /// destroyed and re-created later. Compositors should avoid re-using the
    /// same name if possible.
    ///
    /// The name event will be followed by a done event.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Name {
        #[allow(clippy::doc_lazy_continuation)]
        /// Output name.
        pub name: ::std::string::String,
    }
    impl ::cosplay_codec::Message for Name {
        type Interface = WlOutput;
        const OP_CODE: u16 = 4u16;
        const NAME: &str = "name";
    }
    impl ::cosplay_codec::EncodeMessage for Name {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.name, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for Name {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                name: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Human-readable description of this output.
    ///
    /// Many compositors can produce human-readable descriptions of their
    /// outputs. The client may wish to know this description as well, e.g. for
    /// output selection purposes.
    ///
    /// The description is a UTF-8 string with no convention defined for its
    /// contents. The description is not guaranteed to be unique among all
    /// wl_output globals. Examples might include 'Foocorp 11" Display' or
    /// 'Virtual X11 output via :1'.
    ///
    /// The description event is sent after binding the output object and
    /// whenever the description changes. The description is optional, and may
    /// not be sent at all.
    ///
    /// The description event will be followed by a done event.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Description {
        #[allow(clippy::doc_lazy_continuation)]
        /// Output description.
        pub description: ::std::string::String,
    }
    impl ::cosplay_codec::Message for Description {
        type Interface = WlOutput;
        const OP_CODE: u16 = 5u16;
        const NAME: &str = "description";
    }
    impl ::cosplay_codec::EncodeMessage for Description {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.description, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for Description {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                description: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[derive(Debug)]
    pub enum WlOutputEvent {
        Geometry(Geometry),
        Mode(Mode),
        Done(Done),
        Scale(Scale),
        Name(Name),
        Description(Description),
    }
    impl ::cosplay_codec::Inbound<::cosplay_codec::Event> for WlOutput {
        type Enum = WlOutputEvent;
        fn from_opaque(
            message: ::cosplay_codec::OpaqueMessage,
        ) -> Result<Self::Enum, ::cosplay_codec::IntoInboundError> {
            #[allow(clippy::match_single_binding)]
            match message.opcode() {
                <Geometry as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlOutputEvent::Geometry)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<Geometry>,
                        )
                }
                <Mode as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlOutputEvent::Mode)
                        .map_err(::cosplay_codec::IntoInboundError::from_decode::<Mode>)
                }
                <Done as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlOutputEvent::Done)
                        .map_err(::cosplay_codec::IntoInboundError::from_decode::<Done>)
                }
                <Scale as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlOutputEvent::Scale)
                        .map_err(::cosplay_codec::IntoInboundError::from_decode::<Scale>)
                }
                <Name as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlOutputEvent::Name)
                        .map_err(::cosplay_codec::IntoInboundError::from_decode::<Name>)
                }
                <Description as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlOutputEvent::Description)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<Description>,
                        )
                }
                _ => Err(::cosplay_codec::IntoInboundError::UnknownOpcode(message)),
            }
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Subpixel geometry information.
    ///
    /// This enumeration describes how the physical
    /// pixels on an output are laid out.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum Subpixel {
        #[allow(clippy::doc_lazy_continuation)]
        /// Unknown geometry.
        Unknown,
        #[allow(clippy::doc_lazy_continuation)]
        /// No geometry.
        None,
        #[allow(clippy::doc_lazy_continuation)]
        /// Horizontal RGB.
        HorizontalRgb,
        #[allow(clippy::doc_lazy_continuation)]
        /// Horizontal BGR.
        HorizontalBgr,
        #[allow(clippy::doc_lazy_continuation)]
        /// Vertical RGB.
        VerticalRgb,
        #[allow(clippy::doc_lazy_continuation)]
        /// Vertical BGR.
        VerticalBgr,
        /// Fallback variant for undocumented entry values.
        ///
        /// Stored as an i64 to accommodate for both i32 and u32 reprs.
        Other(i64),
    }
    impl ::cosplay_codec::Enumeration<u32> for Subpixel {
        fn from_repr(repr: u32) -> Self {
            #[allow(clippy::match_single_binding)]
            match repr {
                0 => Subpixel::Unknown,
                1 => Subpixel::None,
                2 => Subpixel::HorizontalRgb,
                3 => Subpixel::HorizontalBgr,
                4 => Subpixel::VerticalRgb,
                5 => Subpixel::VerticalBgr,
                other => Subpixel::Other(other as i64),
            }
        }
        fn to_repr(&self) -> u32 {
            match self {
                Subpixel::Unknown => 0,
                Subpixel::None => 1,
                Subpixel::HorizontalRgb => 2,
                Subpixel::HorizontalBgr => 3,
                Subpixel::VerticalRgb => 4,
                Subpixel::VerticalBgr => 5,
                Subpixel::Other(other) => *other as u32,
            }
        }
    }
    impl ::cosplay_codec::Enumeration<i32> for Subpixel {
        fn from_repr(repr: i32) -> Self {
            #[allow(clippy::match_single_binding)]
            match repr {
                0 => Subpixel::Unknown,
                1 => Subpixel::None,
                2 => Subpixel::HorizontalRgb,
                3 => Subpixel::HorizontalBgr,
                4 => Subpixel::VerticalRgb,
                5 => Subpixel::VerticalBgr,
                other => Subpixel::Other(other as i64),
            }
        }
        fn to_repr(&self) -> i32 {
            match self {
                Subpixel::Unknown => 0,
                Subpixel::None => 1,
                Subpixel::HorizontalRgb => 2,
                Subpixel::HorizontalBgr => 3,
                Subpixel::VerticalRgb => 4,
                Subpixel::VerticalBgr => 5,
                Subpixel::Other(other) => *other as i32,
            }
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Transformation applied to buffer contents.
    ///
    /// This describes transformations that clients and compositors apply to
    /// buffer contents.
    ///
    /// The flipped values correspond to an initial flip around a
    /// vertical axis followed by rotation.
    ///
    /// The purpose is mainly to allow clients to render accordingly and
    /// tell the compositor, so that for fullscreen surfaces, the
    /// compositor will still be able to scan out directly from client
    /// surfaces.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum Transform {
        #[allow(clippy::doc_lazy_continuation)]
        /// No transform.
        Normal,
        #[allow(clippy::doc_lazy_continuation)]
        /// 90 degrees counter-clockwise.
        _90,
        #[allow(clippy::doc_lazy_continuation)]
        /// 180 degrees counter-clockwise.
        _180,
        #[allow(clippy::doc_lazy_continuation)]
        /// 270 degrees counter-clockwise.
        _270,
        #[allow(clippy::doc_lazy_continuation)]
        /// 180 degree flip around a vertical axis.
        Flipped,
        #[allow(clippy::doc_lazy_continuation)]
        /// Flip and rotate 90 degrees counter-clockwise.
        Flipped90,
        #[allow(clippy::doc_lazy_continuation)]
        /// Flip and rotate 180 degrees counter-clockwise.
        Flipped180,
        #[allow(clippy::doc_lazy_continuation)]
        /// Flip and rotate 270 degrees counter-clockwise.
        Flipped270,
        /// Fallback variant for undocumented entry values.
        ///
        /// Stored as an i64 to accommodate for both i32 and u32 reprs.
        Other(i64),
    }
    impl ::cosplay_codec::Enumeration<u32> for Transform {
        fn from_repr(repr: u32) -> Self {
            #[allow(clippy::match_single_binding)]
            match repr {
                0 => Transform::Normal,
                1 => Transform::_90,
                2 => Transform::_180,
                3 => Transform::_270,
                4 => Transform::Flipped,
                5 => Transform::Flipped90,
                6 => Transform::Flipped180,
                7 => Transform::Flipped270,
                other => Transform::Other(other as i64),
            }
        }
        fn to_repr(&self) -> u32 {
            match self {
                Transform::Normal => 0,
                Transform::_90 => 1,
                Transform::_180 => 2,
                Transform::_270 => 3,
                Transform::Flipped => 4,
                Transform::Flipped90 => 5,
                Transform::Flipped180 => 6,
                Transform::Flipped270 => 7,
                Transform::Other(other) => *other as u32,
            }
        }
    }
    impl ::cosplay_codec::Enumeration<i32> for Transform {
        fn from_repr(repr: i32) -> Self {
            #[allow(clippy::match_single_binding)]
            match repr {
                0 => Transform::Normal,
                1 => Transform::_90,
                2 => Transform::_180,
                3 => Transform::_270,
                4 => Transform::Flipped,
                5 => Transform::Flipped90,
                6 => Transform::Flipped180,
                7 => Transform::Flipped270,
                other => Transform::Other(other as i64),
            }
        }
        fn to_repr(&self) -> i32 {
            match self {
                Transform::Normal => 0,
                Transform::_90 => 1,
                Transform::_180 => 2,
                Transform::_270 => 3,
                Transform::Flipped => 4,
                Transform::Flipped90 => 5,
                Transform::Flipped180 => 6,
                Transform::Flipped270 => 7,
                Transform::Other(other) => *other as i32,
            }
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Mode information.
    ///
    /// These flags describe properties of an output mode.
    /// They are used in the flags bitfield of the mode event.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct OutputMode(u32);
    impl OutputMode {
        #[allow(clippy::doc_lazy_continuation)]
        /// Indicates this is the current mode.
        pub const CURRENT: OutputMode = OutputMode(1);
        #[allow(clippy::doc_lazy_continuation)]
        /// Indicates this is the preferred mode.
        pub const PREFERRED: OutputMode = OutputMode(2);
        /// Create an empty instance with its internal value set to zero.
        pub const fn empty() -> Self {
            OutputMode(0)
        }
        /// Get the internal bitfield value.
        pub const fn bits(&self) -> u32 {
            self.0
        }
        pub const fn contains(&self, other: Self) -> bool {
            (self.0 & other.0) == other.0
        }
    }
    impl ::std::ops::BitOr for OutputMode {
        type Output = Self;
        fn bitor(self, rhs: Self) -> Self {
            OutputMode(self.0 | rhs.0)
        }
    }
    impl ::std::ops::BitAnd for OutputMode {
        type Output = Self;
        fn bitand(self, rhs: Self) -> Self {
            OutputMode(self.0 & rhs.0)
        }
    }
    impl ::std::ops::Sub for OutputMode {
        type Output = Self;
        fn sub(self, rhs: Self) -> Self {
            OutputMode(self.0 & !rhs.0)
        }
    }
    impl ::cosplay_codec::Enumeration<u32> for OutputMode {
        fn from_repr(repr: u32) -> Self {
            Self(repr)
        }
        fn to_repr(&self) -> u32 {
            self.0
        }
    }
}
pub mod wl_region {
    #[allow(clippy::doc_lazy_continuation)]
    /// Region interface.
    ///
    /// A region object describes an area.
    ///
    /// Region objects are used to describe the opaque and input
    /// regions of a surface.
    pub struct WlRegion;
    impl ::cosplay_codec::Interface for WlRegion {
        const NAME: &str = "wl_region";
        const VERSION: u32 = 7u32;
        const FROZEN: bool = false;
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Destroy region.
    ///
    /// Destroy the region.  This will invalidate the object ID.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Destroy;
    impl ::cosplay_codec::Message for Destroy {
        type Interface = WlRegion;
        const OP_CODE: u16 = 0u16;
        const NAME: &str = "destroy";
    }
    impl ::cosplay_codec::EncodeMessage for Destroy {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {}
    }
    impl ::cosplay_codec::DecodeMessage for Destroy {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self)
        }
    }
    impl ::cosplay_codec::ReleaseRequest for WlRegion {
        type Message = Destroy;
        fn message() -> Self::Message {
            Destroy
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Add rectangle to region.
    ///
    /// Add the specified rectangle to the region.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Add {
        #[allow(clippy::doc_lazy_continuation)]
        /// Region-local x coordinate.
        pub x: i32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Region-local y coordinate.
        pub y: i32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Rectangle width.
        pub width: i32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Rectangle height.
        pub height: i32,
    }
    impl ::cosplay_codec::Message for Add {
        type Interface = WlRegion;
        const OP_CODE: u16 = 1u16;
        const NAME: &str = "add";
    }
    impl ::cosplay_codec::EncodeMessage for Add {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.x, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.y, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.width, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.height, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for Add {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                x: ::cosplay_codec::ParseArgument::parse(_bag)?,
                y: ::cosplay_codec::ParseArgument::parse(_bag)?,
                width: ::cosplay_codec::ParseArgument::parse(_bag)?,
                height: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Subtract rectangle from region.
    ///
    /// Subtract the specified rectangle from the region.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Subtract {
        #[allow(clippy::doc_lazy_continuation)]
        /// Region-local x coordinate.
        pub x: i32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Region-local y coordinate.
        pub y: i32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Rectangle width.
        pub width: i32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Rectangle height.
        pub height: i32,
    }
    impl ::cosplay_codec::Message for Subtract {
        type Interface = WlRegion;
        const OP_CODE: u16 = 2u16;
        const NAME: &str = "subtract";
    }
    impl ::cosplay_codec::EncodeMessage for Subtract {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.x, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.y, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.width, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.height, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for Subtract {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                x: ::cosplay_codec::ParseArgument::parse(_bag)?,
                y: ::cosplay_codec::ParseArgument::parse(_bag)?,
                width: ::cosplay_codec::ParseArgument::parse(_bag)?,
                height: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[derive(Debug)]
    pub enum WlRegionRequest {
        Destroy(Destroy),
        Add(Add),
        Subtract(Subtract),
    }
    impl ::cosplay_codec::Inbound<::cosplay_codec::Request> for WlRegion {
        type Enum = WlRegionRequest;
        fn from_opaque(
            message: ::cosplay_codec::OpaqueMessage,
        ) -> Result<Self::Enum, ::cosplay_codec::IntoInboundError> {
            #[allow(clippy::match_single_binding)]
            match message.opcode() {
                <Destroy as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlRegionRequest::Destroy)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<Destroy>,
                        )
                }
                <Add as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlRegionRequest::Add)
                        .map_err(::cosplay_codec::IntoInboundError::from_decode::<Add>)
                }
                <Subtract as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlRegionRequest::Subtract)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<Subtract>,
                        )
                }
                _ => Err(::cosplay_codec::IntoInboundError::UnknownOpcode(message)),
            }
        }
    }
    #[derive(Debug)]
    pub enum WlRegionEvent {}
    impl ::cosplay_codec::Inbound<::cosplay_codec::Event> for WlRegion {
        type Enum = WlRegionEvent;
        fn from_opaque(
            message: ::cosplay_codec::OpaqueMessage,
        ) -> Result<Self::Enum, ::cosplay_codec::IntoInboundError> {
            #[allow(clippy::match_single_binding)]
            match message.opcode() {
                _ => Err(::cosplay_codec::IntoInboundError::UnknownOpcode(message)),
            }
        }
    }
}
pub mod wl_subcompositor {
    #[allow(clippy::doc_lazy_continuation)]
    /// Sub-surface compositing.
    ///
    /// The global interface exposing sub-surface compositing capabilities.
    /// A wl_surface, that has sub-surfaces associated, is called the
    /// parent surface. Sub-surfaces can be arbitrarily nested and create
    /// a tree of sub-surfaces.
    ///
    /// The root surface in a tree of sub-surfaces is the main
    /// surface. The main surface cannot be a sub-surface, because
    /// sub-surfaces must always have a parent.
    ///
    /// A main surface with its sub-surfaces forms a (compound) window.
    /// For window management purposes, this set of wl_surface objects is
    /// to be considered as a single window, and it should also behave as
    /// such.
    ///
    /// The aim of sub-surfaces is to offload some of the compositing work
    /// within a window from clients to the compositor. A prime example is
    /// a video player with decorations and video in separate wl_surface
    /// objects. This should allow the compositor to pass YUV video buffer
    /// processing to dedicated overlay hardware when possible.
    pub struct WlSubcompositor;
    impl ::cosplay_codec::Interface for WlSubcompositor {
        const NAME: &str = "wl_subcompositor";
        const VERSION: u32 = 1u32;
        const FROZEN: bool = false;
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Unbind from the subcompositor interface.
    ///
    /// Informs the server that the client will not be using this
    /// protocol object anymore. This does not affect any other
    /// objects, wl_subsurface objects included.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Destroy;
    impl ::cosplay_codec::Message for Destroy {
        type Interface = WlSubcompositor;
        const OP_CODE: u16 = 0u16;
        const NAME: &str = "destroy";
    }
    impl ::cosplay_codec::EncodeMessage for Destroy {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {}
    }
    impl ::cosplay_codec::DecodeMessage for Destroy {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self)
        }
    }
    impl ::cosplay_codec::ReleaseRequest for WlSubcompositor {
        type Message = Destroy;
        fn message() -> Self::Message {
            Destroy
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Give a surface the role sub-surface.
    ///
    /// Create a sub-surface interface for the given surface, and
    /// associate it with the given parent surface. This turns a
    /// plain wl_surface into a sub-surface.
    ///
    /// The to-be sub-surface must not already have another role, and it
    /// must not have an existing wl_subsurface object. Otherwise the
    /// bad_surface protocol error is raised.
    ///
    /// Adding sub-surfaces to a parent is a double-buffered operation on the
    /// parent (see wl_surface.commit). The effect of adding a sub-surface
    /// becomes visible on the next time the state of the parent surface is
    /// applied.
    ///
    /// The parent surface must not be one of the child surface's descendants,
    /// and the parent must be different from the child surface, otherwise the
    /// bad_parent protocol error is raised.
    ///
    /// This request modifies the behaviour of wl_surface.commit request on
    /// the sub-surface, see the documentation on wl_subsurface interface.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct GetSubsurface {
        #[allow(clippy::doc_lazy_continuation)]
        /// The new sub-surface object ID.
        pub id: ::cosplay_codec::ObjectId<crate::wl_subsurface::WlSubsurface>,
        #[allow(clippy::doc_lazy_continuation)]
        /// The surface to be turned into a sub-surface.
        pub surface: ::cosplay_codec::ObjectId<crate::wl_surface::WlSurface>,
        #[allow(clippy::doc_lazy_continuation)]
        /// The parent surface.
        pub parent: ::cosplay_codec::ObjectId<crate::wl_surface::WlSurface>,
    }
    impl ::cosplay_codec::Message for GetSubsurface {
        type Interface = WlSubcompositor;
        const OP_CODE: u16 = 1u16;
        const NAME: &str = "get_subsurface";
    }
    impl ::cosplay_codec::EncodeMessage for GetSubsurface {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.id, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.surface, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.parent, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for GetSubsurface {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                id: ::cosplay_codec::ParseArgument::parse(_bag)?,
                surface: ::cosplay_codec::ParseArgument::parse(_bag)?,
                parent: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[derive(Debug)]
    pub enum WlSubcompositorRequest {
        Destroy(Destroy),
        GetSubsurface(GetSubsurface),
    }
    impl ::cosplay_codec::Inbound<::cosplay_codec::Request> for WlSubcompositor {
        type Enum = WlSubcompositorRequest;
        fn from_opaque(
            message: ::cosplay_codec::OpaqueMessage,
        ) -> Result<Self::Enum, ::cosplay_codec::IntoInboundError> {
            #[allow(clippy::match_single_binding)]
            match message.opcode() {
                <Destroy as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlSubcompositorRequest::Destroy)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<Destroy>,
                        )
                }
                <GetSubsurface as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlSubcompositorRequest::GetSubsurface)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<
                                GetSubsurface,
                            >,
                        )
                }
                _ => Err(::cosplay_codec::IntoInboundError::UnknownOpcode(message)),
            }
        }
    }
    #[derive(Debug)]
    pub enum WlSubcompositorEvent {}
    impl ::cosplay_codec::Inbound<::cosplay_codec::Event> for WlSubcompositor {
        type Enum = WlSubcompositorEvent;
        fn from_opaque(
            message: ::cosplay_codec::OpaqueMessage,
        ) -> Result<Self::Enum, ::cosplay_codec::IntoInboundError> {
            #[allow(clippy::match_single_binding)]
            match message.opcode() {
                _ => Err(::cosplay_codec::IntoInboundError::UnknownOpcode(message)),
            }
        }
    }
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum Error {
        #[allow(clippy::doc_lazy_continuation)]
        /// The to-be sub-surface is invalid.
        BadSurface,
        #[allow(clippy::doc_lazy_continuation)]
        /// The to-be sub-surface parent is invalid.
        BadParent,
        /// Fallback variant for undocumented entry values.
        ///
        /// Stored as an i64 to accommodate for both i32 and u32 reprs.
        Other(i64),
    }
    impl ::cosplay_codec::Enumeration<u32> for Error {
        fn from_repr(repr: u32) -> Self {
            #[allow(clippy::match_single_binding)]
            match repr {
                0 => Error::BadSurface,
                1 => Error::BadParent,
                other => Error::Other(other as i64),
            }
        }
        fn to_repr(&self) -> u32 {
            match self {
                Error::BadSurface => 0,
                Error::BadParent => 1,
                Error::Other(other) => *other as u32,
            }
        }
    }
    impl ::cosplay_codec::Enumeration<i32> for Error {
        fn from_repr(repr: i32) -> Self {
            #[allow(clippy::match_single_binding)]
            match repr {
                0 => Error::BadSurface,
                1 => Error::BadParent,
                other => Error::Other(other as i64),
            }
        }
        fn to_repr(&self) -> i32 {
            match self {
                Error::BadSurface => 0,
                Error::BadParent => 1,
                Error::Other(other) => *other as i32,
            }
        }
    }
}
pub mod wl_subsurface {
    #[allow(clippy::doc_lazy_continuation)]
    /// Sub-surface interface to a wl_surface.
    ///
    /// An additional interface to a wl_surface object, which has been
    /// made a sub-surface. A sub-surface has one parent surface. A
    /// sub-surface's size and position are not limited to that of the parent.
    /// Particularly, a sub-surface is not automatically clipped to its
    /// parent's area.
    ///
    /// A sub-surface becomes mapped, when a non-NULL wl_buffer is applied
    /// and the parent surface is mapped. The order of which one happens
    /// first is irrelevant. A sub-surface is hidden if the parent becomes
    /// hidden, or if a NULL wl_buffer is applied. These rules apply
    /// recursively through the tree of surfaces.
    ///
    /// A sub-surface can be in one of two modes. The possible modes are
    /// synchronized and desynchronized, see methods wl_subsurface.set_sync and
    /// wl_subsurface.set_desync.
    ///
    /// The main surface can be thought to be always in desynchronized mode,
    /// since it does not have a parent in the sub-surfaces sense.
    ///
    /// Even if a sub-surface is in desynchronized mode, it will behave as
    /// in synchronized mode, if its parent surface behaves as in
    /// synchronized mode. This rule is applied recursively throughout the
    /// tree of surfaces. This means, that one can set a sub-surface into
    /// synchronized mode, and then assume that all its child and grand-child
    /// sub-surfaces are synchronized, too, without explicitly setting them.
    ///
    /// If a surface behaves as in synchronized mode, it is effectively
    /// synchronized, otherwise it is effectively desynchronized.
    ///
    /// A sub-surface is initially in the synchronized mode.
    ///
    /// The wl_subsurface interface has requests which modify double-buffered
    /// state of the parent surface (wl_subsurface.set_position, .place_above and
    /// .place_below).
    ///
    /// Destroying a sub-surface takes effect immediately. If you need to
    /// synchronize the removal of a sub-surface to the parent surface update,
    /// unmap the sub-surface first by attaching a NULL wl_buffer, update parent,
    /// and then destroy the sub-surface.
    ///
    /// If the parent wl_surface object is destroyed, the sub-surface is
    /// unmapped.
    ///
    /// A sub-surface never has the keyboard focus of any seat.
    ///
    /// The wl_surface.offset request is ignored: clients must use set_position
    /// instead to move the sub-surface.
    pub struct WlSubsurface;
    impl ::cosplay_codec::Interface for WlSubsurface {
        const NAME: &str = "wl_subsurface";
        const VERSION: u32 = 1u32;
        const FROZEN: bool = false;
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Remove sub-surface interface.
    ///
    /// The sub-surface interface is removed from the wl_surface object
    /// that was turned into a sub-surface with a
    /// wl_subcompositor.get_subsurface request. The wl_surface's association
    /// to the parent is deleted. The wl_surface is unmapped immediately.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Destroy;
    impl ::cosplay_codec::Message for Destroy {
        type Interface = WlSubsurface;
        const OP_CODE: u16 = 0u16;
        const NAME: &str = "destroy";
    }
    impl ::cosplay_codec::EncodeMessage for Destroy {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {}
    }
    impl ::cosplay_codec::DecodeMessage for Destroy {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self)
        }
    }
    impl ::cosplay_codec::ReleaseRequest for WlSubsurface {
        type Message = Destroy;
        fn message() -> Self::Message {
            Destroy
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Reposition the sub-surface.
    ///
    /// This sets the position of the sub-surface, relative to the parent
    /// surface.
    ///
    /// The sub-surface will be moved so that its origin (top left
    /// corner pixel) will be at the location x, y of the parent surface
    /// coordinate system. The coordinates are not restricted to the parent
    /// surface area. Negative values are allowed.
    ///
    /// The initial position is 0, 0.
    ///
    /// Position is double-buffered state on the parent surface, see
    /// wl_subsurface and wl_surface.commit for more information.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct SetPosition {
        #[allow(clippy::doc_lazy_continuation)]
        /// X coordinate in the parent surface.
        pub x: i32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Y coordinate in the parent surface.
        pub y: i32,
    }
    impl ::cosplay_codec::Message for SetPosition {
        type Interface = WlSubsurface;
        const OP_CODE: u16 = 1u16;
        const NAME: &str = "set_position";
    }
    impl ::cosplay_codec::EncodeMessage for SetPosition {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.x, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.y, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for SetPosition {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                x: ::cosplay_codec::ParseArgument::parse(_bag)?,
                y: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Restack the sub-surface.
    ///
    /// This sub-surface is taken from the stack, and put back just
    /// above the reference surface, changing the z-order of the sub-surfaces.
    /// The reference surface must be one of the sibling surfaces, or the
    /// parent surface. Using any other surface, including this sub-surface,
    /// will cause a protocol error.
    ///
    /// A new sub-surface is initially added as the top-most in the stack
    /// of its siblings and parent.
    ///
    /// Z-order is double-buffered state on the parent surface, see
    /// wl_subsurface and wl_surface.commit for more information.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct PlaceAbove {
        #[allow(clippy::doc_lazy_continuation)]
        /// The reference surface.
        pub sibling: ::cosplay_codec::ObjectId<crate::wl_surface::WlSurface>,
    }
    impl ::cosplay_codec::Message for PlaceAbove {
        type Interface = WlSubsurface;
        const OP_CODE: u16 = 2u16;
        const NAME: &str = "place_above";
    }
    impl ::cosplay_codec::EncodeMessage for PlaceAbove {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.sibling, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for PlaceAbove {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                sibling: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Restack the sub-surface.
    ///
    /// The sub-surface is placed just below the reference surface.
    ///
    /// See wl_subsurface.place_above.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct PlaceBelow {
        #[allow(clippy::doc_lazy_continuation)]
        /// The reference surface.
        pub sibling: ::cosplay_codec::ObjectId<crate::wl_surface::WlSurface>,
    }
    impl ::cosplay_codec::Message for PlaceBelow {
        type Interface = WlSubsurface;
        const OP_CODE: u16 = 3u16;
        const NAME: &str = "place_below";
    }
    impl ::cosplay_codec::EncodeMessage for PlaceBelow {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.sibling, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for PlaceBelow {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                sibling: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Set sub-surface to synchronized mode.
    ///
    /// Change the commit behaviour of the sub-surface to synchronized
    /// mode.
    ///
    /// See wl_subsurface and wl_surface.commit for more information.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct SetSync;
    impl ::cosplay_codec::Message for SetSync {
        type Interface = WlSubsurface;
        const OP_CODE: u16 = 4u16;
        const NAME: &str = "set_sync";
    }
    impl ::cosplay_codec::EncodeMessage for SetSync {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {}
    }
    impl ::cosplay_codec::DecodeMessage for SetSync {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self)
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Set sub-surface to desynchronized mode.
    ///
    /// Change the commit behaviour of the sub-surface to desynchronized
    /// mode.
    ///
    /// See wl_subsurface and wl_surface.commit for more information.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct SetDesync;
    impl ::cosplay_codec::Message for SetDesync {
        type Interface = WlSubsurface;
        const OP_CODE: u16 = 5u16;
        const NAME: &str = "set_desync";
    }
    impl ::cosplay_codec::EncodeMessage for SetDesync {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {}
    }
    impl ::cosplay_codec::DecodeMessage for SetDesync {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self)
        }
    }
    #[derive(Debug)]
    pub enum WlSubsurfaceRequest {
        Destroy(Destroy),
        SetPosition(SetPosition),
        PlaceAbove(PlaceAbove),
        PlaceBelow(PlaceBelow),
        SetSync(SetSync),
        SetDesync(SetDesync),
    }
    impl ::cosplay_codec::Inbound<::cosplay_codec::Request> for WlSubsurface {
        type Enum = WlSubsurfaceRequest;
        fn from_opaque(
            message: ::cosplay_codec::OpaqueMessage,
        ) -> Result<Self::Enum, ::cosplay_codec::IntoInboundError> {
            #[allow(clippy::match_single_binding)]
            match message.opcode() {
                <Destroy as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlSubsurfaceRequest::Destroy)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<Destroy>,
                        )
                }
                <SetPosition as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlSubsurfaceRequest::SetPosition)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<SetPosition>,
                        )
                }
                <PlaceAbove as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlSubsurfaceRequest::PlaceAbove)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<PlaceAbove>,
                        )
                }
                <PlaceBelow as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlSubsurfaceRequest::PlaceBelow)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<PlaceBelow>,
                        )
                }
                <SetSync as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlSubsurfaceRequest::SetSync)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<SetSync>,
                        )
                }
                <SetDesync as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlSubsurfaceRequest::SetDesync)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<SetDesync>,
                        )
                }
                _ => Err(::cosplay_codec::IntoInboundError::UnknownOpcode(message)),
            }
        }
    }
    #[derive(Debug)]
    pub enum WlSubsurfaceEvent {}
    impl ::cosplay_codec::Inbound<::cosplay_codec::Event> for WlSubsurface {
        type Enum = WlSubsurfaceEvent;
        fn from_opaque(
            message: ::cosplay_codec::OpaqueMessage,
        ) -> Result<Self::Enum, ::cosplay_codec::IntoInboundError> {
            #[allow(clippy::match_single_binding)]
            match message.opcode() {
                _ => Err(::cosplay_codec::IntoInboundError::UnknownOpcode(message)),
            }
        }
    }
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum Error {
        #[allow(clippy::doc_lazy_continuation)]
        /// Wl_surface is not a sibling or the parent.
        BadSurface,
        /// Fallback variant for undocumented entry values.
        ///
        /// Stored as an i64 to accommodate for both i32 and u32 reprs.
        Other(i64),
    }
    impl ::cosplay_codec::Enumeration<u32> for Error {
        fn from_repr(repr: u32) -> Self {
            #[allow(clippy::match_single_binding)]
            match repr {
                0 => Error::BadSurface,
                other => Error::Other(other as i64),
            }
        }
        fn to_repr(&self) -> u32 {
            match self {
                Error::BadSurface => 0,
                Error::Other(other) => *other as u32,
            }
        }
    }
    impl ::cosplay_codec::Enumeration<i32> for Error {
        fn from_repr(repr: i32) -> Self {
            #[allow(clippy::match_single_binding)]
            match repr {
                0 => Error::BadSurface,
                other => Error::Other(other as i64),
            }
        }
        fn to_repr(&self) -> i32 {
            match self {
                Error::BadSurface => 0,
                Error::Other(other) => *other as i32,
            }
        }
    }
}
pub mod wl_fixes {
    #[allow(clippy::doc_lazy_continuation)]
    /// Wayland protocol fixes.
    ///
    /// This global fixes problems with other core-protocol interfaces that
    /// cannot be fixed in these interfaces themselves.
    pub struct WlFixes;
    impl ::cosplay_codec::Interface for WlFixes {
        const NAME: &str = "wl_fixes";
        const VERSION: u32 = 2u32;
        const FROZEN: bool = false;
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Destroys this object.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Destroy;
    impl ::cosplay_codec::Message for Destroy {
        type Interface = WlFixes;
        const OP_CODE: u16 = 0u16;
        const NAME: &str = "destroy";
    }
    impl ::cosplay_codec::EncodeMessage for Destroy {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {}
    }
    impl ::cosplay_codec::DecodeMessage for Destroy {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self)
        }
    }
    impl ::cosplay_codec::ReleaseRequest for WlFixes {
        type Message = Destroy;
        fn message() -> Self::Message {
            Destroy
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Destroy a wl_registry.
    ///
    /// This request destroys a wl_registry object.
    ///
    /// The client should no longer use the wl_registry after making this
    /// request.
    ///
    /// The compositor will emit a wl_display.delete_id event with the object ID
    /// of the registry and will no longer emit any events on the registry. The
    /// client should re-use the object ID once it receives the
    /// wl_display.delete_id event.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct DestroyRegistry {
        #[allow(clippy::doc_lazy_continuation)]
        /// The registry to destroy.
        pub registry: ::cosplay_codec::ObjectId<crate::wl_registry::WlRegistry>,
    }
    impl ::cosplay_codec::Message for DestroyRegistry {
        type Interface = WlFixes;
        const OP_CODE: u16 = 1u16;
        const NAME: &str = "destroy_registry";
    }
    impl ::cosplay_codec::EncodeMessage for DestroyRegistry {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.registry, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for DestroyRegistry {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                registry: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Acknowledge global removal.
    ///
    /// Acknowledge the removal of the specified global.
    ///
    /// If no global with the specified name exists or the global is not removed,
    /// the wl_fixes.invalid_ack_remove protocol error will be posted.
    ///
    /// Due to the Wayland protocol being asynchronous, the wl_global objects
    /// cannot be destroyed immediately. For example, if a wl_global is removed
    /// and a client attempts to bind that global around same time, it can
    /// result in a protocol error due to an unknown global name in the bind
    /// request.
    ///
    /// In order to avoid crashing clients, the compositor should remove the
    /// wl_global once it is guaranteed that no more bind requests will come.
    ///
    /// The wl_fixes.ack_global_remove() request is used to signal to the
    /// compositor that the client will not bind the given global anymore. After
    /// all clients acknowledge the removal of the global, the compositor can
    /// safely destroy it.
    ///
    /// The client must call the wl_fixes.ack_global_remove() request in
    /// response to a wl_registry.global_remove() event even if it did not bind
    /// the corresponding global.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct AckGlobalRemove {
        #[allow(clippy::doc_lazy_continuation)]
        /// The registry object.
        pub registry: ::cosplay_codec::ObjectId<crate::wl_registry::WlRegistry>,
        #[allow(clippy::doc_lazy_continuation)]
        /// Unique name of the global.
        pub name: u32,
    }
    impl ::cosplay_codec::Message for AckGlobalRemove {
        type Interface = WlFixes;
        const OP_CODE: u16 = 2u16;
        const NAME: &str = "ack_global_remove";
    }
    impl ::cosplay_codec::EncodeMessage for AckGlobalRemove {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.registry, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.name, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for AckGlobalRemove {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                registry: ::cosplay_codec::ParseArgument::parse(_bag)?,
                name: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[derive(Debug)]
    pub enum WlFixesRequest {
        Destroy(Destroy),
        DestroyRegistry(DestroyRegistry),
        AckGlobalRemove(AckGlobalRemove),
    }
    impl ::cosplay_codec::Inbound<::cosplay_codec::Request> for WlFixes {
        type Enum = WlFixesRequest;
        fn from_opaque(
            message: ::cosplay_codec::OpaqueMessage,
        ) -> Result<Self::Enum, ::cosplay_codec::IntoInboundError> {
            #[allow(clippy::match_single_binding)]
            match message.opcode() {
                <Destroy as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlFixesRequest::Destroy)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<Destroy>,
                        )
                }
                <DestroyRegistry as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlFixesRequest::DestroyRegistry)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<
                                DestroyRegistry,
                            >,
                        )
                }
                <AckGlobalRemove as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(WlFixesRequest::AckGlobalRemove)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<
                                AckGlobalRemove,
                            >,
                        )
                }
                _ => Err(::cosplay_codec::IntoInboundError::UnknownOpcode(message)),
            }
        }
    }
    #[derive(Debug)]
    pub enum WlFixesEvent {}
    impl ::cosplay_codec::Inbound<::cosplay_codec::Event> for WlFixes {
        type Enum = WlFixesEvent;
        fn from_opaque(
            message: ::cosplay_codec::OpaqueMessage,
        ) -> Result<Self::Enum, ::cosplay_codec::IntoInboundError> {
            #[allow(clippy::match_single_binding)]
            match message.opcode() {
                _ => Err(::cosplay_codec::IntoInboundError::UnknownOpcode(message)),
            }
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Wl_fixes error values.
    ///
    /// These errors can be emitted in response to wl_fixes requests.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum Error {
        #[allow(clippy::doc_lazy_continuation)]
        /// Unknown global or the global is not removed.
        InvalidAckRemove,
        /// Fallback variant for undocumented entry values.
        ///
        /// Stored as an i64 to accommodate for both i32 and u32 reprs.
        Other(i64),
    }
    impl ::cosplay_codec::Enumeration<u32> for Error {
        fn from_repr(repr: u32) -> Self {
            #[allow(clippy::match_single_binding)]
            match repr {
                0 => Error::InvalidAckRemove,
                other => Error::Other(other as i64),
            }
        }
        fn to_repr(&self) -> u32 {
            match self {
                Error::InvalidAckRemove => 0,
                Error::Other(other) => *other as u32,
            }
        }
    }
    impl ::cosplay_codec::Enumeration<i32> for Error {
        fn from_repr(repr: i32) -> Self {
            #[allow(clippy::match_single_binding)]
            match repr {
                0 => Error::InvalidAckRemove,
                other => Error::Other(other as i64),
            }
        }
        fn to_repr(&self) -> i32 {
            match self {
                Error::InvalidAckRemove => 0,
                Error::Other(other) => *other as i32,
            }
        }
    }
}

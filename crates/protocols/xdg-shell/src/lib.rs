pub mod xdg_wm_base {
    #[allow(clippy::doc_lazy_continuation)]
    /// Create desktop-style surfaces.
    ///
    /// The xdg_wm_base interface is exposed as a global object enabling clients
    /// to turn their wl_surfaces into windows in a desktop environment. It
    /// defines the basic functionality needed for clients and the compositor to
    /// create windows that can be dragged, resized, maximized, etc, as well as
    /// creating transient windows such as popup menus.
    pub struct XdgWmBase;
    impl ::cosplay_codec::Interface for XdgWmBase {
        const NAME: &str = "xdg_wm_base";
        const VERSION: u32 = 7u32;
        const FROZEN: bool = false;
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Destroy xdg_wm_base.
    ///
    /// Destroy this xdg_wm_base object.
    ///
    /// Destroying a bound xdg_wm_base object while there are surfaces
    /// still alive created by this xdg_wm_base object instance is illegal
    /// and will result in a defunct_surfaces error.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Destroy;
    impl ::cosplay_codec::Message for Destroy {
        type Interface = XdgWmBase;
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
    impl ::cosplay_codec::ReleaseRequest for XdgWmBase {
        type Message = Destroy;
        fn message() -> Self::Message {
            Destroy
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Create a positioner object.
    ///
    /// Create a positioner object. A positioner object is used to position
    /// surfaces relative to some parent surface. See the interface description
    /// and xdg_surface.get_popup for details.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct CreatePositioner {
        #[allow(clippy::doc_lazy_continuation)]
        pub id: ::cosplay_codec::ObjectId<crate::xdg_positioner::XdgPositioner>,
    }
    impl ::cosplay_codec::Message for CreatePositioner {
        type Interface = XdgWmBase;
        const OP_CODE: u16 = 1u16;
        const NAME: &str = "create_positioner";
    }
    impl ::cosplay_codec::EncodeMessage for CreatePositioner {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.id, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for CreatePositioner {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                id: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Create a shell surface from a surface.
    ///
    /// This creates an xdg_surface for the given surface. An xdg_surface is
    /// used as basis to define a role to a given surface, such as xdg_toplevel
    /// or xdg_popup. It also manages functionality shared between xdg_surface
    /// based surface roles.
    ///
    /// While xdg_surface itself is not a role, the corresponding surface may
    /// only be assigned a role extending xdg_surface, such as xdg_toplevel or
    /// xdg_popup. It is illegal to create an xdg_surface for a wl_surface which
    /// already has an assigned role and this will result in a role error.
    ///
    /// See the documentation of xdg_surface for more details about what an
    /// xdg_surface is and how it is used.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct GetXdgSurface {
        #[allow(clippy::doc_lazy_continuation)]
        pub id: ::cosplay_codec::ObjectId<crate::xdg_surface::XdgSurface>,
        #[allow(clippy::doc_lazy_continuation)]
        pub surface: ::cosplay_codec::ObjectId<
            cosplay_protocols_wayland::wl_surface::WlSurface,
        >,
    }
    impl ::cosplay_codec::Message for GetXdgSurface {
        type Interface = XdgWmBase;
        const OP_CODE: u16 = 2u16;
        const NAME: &str = "get_xdg_surface";
    }
    impl ::cosplay_codec::EncodeMessage for GetXdgSurface {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.id, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.surface, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for GetXdgSurface {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                id: ::cosplay_codec::ParseArgument::parse(_bag)?,
                surface: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Respond to a ping event.
    ///
    /// A client must respond to a ping event with a pong request or
    /// the client may be deemed unresponsive. See xdg_wm_base.ping
    /// and xdg_wm_base.error.unresponsive.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Pong {
        #[allow(clippy::doc_lazy_continuation)]
        /// Serial of the ping event.
        pub serial: u32,
    }
    impl ::cosplay_codec::Message for Pong {
        type Interface = XdgWmBase;
        const OP_CODE: u16 = 3u16;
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
    #[derive(Debug)]
    pub enum XdgWmBaseRequest {
        Destroy(Destroy),
        CreatePositioner(CreatePositioner),
        GetXdgSurface(GetXdgSurface),
        Pong(Pong),
    }
    impl ::cosplay_codec::Inbound<::cosplay_codec::Request> for XdgWmBase {
        type Enum = XdgWmBaseRequest;
        fn from_opaque(
            message: ::cosplay_codec::OpaqueMessage,
        ) -> Result<Self::Enum, ::cosplay_codec::IntoInboundError> {
            #[allow(clippy::match_single_binding)]
            match message.opcode() {
                <Destroy as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(XdgWmBaseRequest::Destroy)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<Destroy>,
                        )
                }
                <CreatePositioner as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(XdgWmBaseRequest::CreatePositioner)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<
                                CreatePositioner,
                            >,
                        )
                }
                <GetXdgSurface as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(XdgWmBaseRequest::GetXdgSurface)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<
                                GetXdgSurface,
                            >,
                        )
                }
                <Pong as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(XdgWmBaseRequest::Pong)
                        .map_err(::cosplay_codec::IntoInboundError::from_decode::<Pong>)
                }
                _ => Err(::cosplay_codec::IntoInboundError::UnknownOpcode(message)),
            }
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Check if the client is alive.
    ///
    /// The ping event asks the client if it's still alive. Pass the
    /// serial specified in the event back to the compositor by sending
    /// a "pong" request back with the specified serial. See xdg_wm_base.pong.
    ///
    /// Compositors can use this to determine if the client is still
    /// alive. It's unspecified what will happen if the client doesn't
    /// respond to the ping request, or in what timeframe. Clients should
    /// try to respond in a reasonable amount of time. The “unresponsive”
    /// error is provided for compositors that wish to disconnect unresponsive
    /// clients.
    ///
    /// A compositor is free to ping in any way it wants, but a client must
    /// always respond to any xdg_wm_base object it created.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Ping {
        #[allow(clippy::doc_lazy_continuation)]
        /// Pass this to the pong request.
        pub serial: u32,
    }
    impl ::cosplay_codec::Message for Ping {
        type Interface = XdgWmBase;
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
    #[derive(Debug)]
    pub enum XdgWmBaseEvent {
        Ping(Ping),
    }
    impl ::cosplay_codec::Inbound<::cosplay_codec::Event> for XdgWmBase {
        type Enum = XdgWmBaseEvent;
        fn from_opaque(
            message: ::cosplay_codec::OpaqueMessage,
        ) -> Result<Self::Enum, ::cosplay_codec::IntoInboundError> {
            #[allow(clippy::match_single_binding)]
            match message.opcode() {
                <Ping as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(XdgWmBaseEvent::Ping)
                        .map_err(::cosplay_codec::IntoInboundError::from_decode::<Ping>)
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
        /// Xdg_wm_base was destroyed before children.
        DefunctSurfaces,
        #[allow(clippy::doc_lazy_continuation)]
        /// The client tried to map or destroy a non-topmost popup.
        NotTheTopmostPopup,
        #[allow(clippy::doc_lazy_continuation)]
        /// The client specified an invalid popup parent surface.
        InvalidPopupParent,
        #[allow(clippy::doc_lazy_continuation)]
        /// The client provided an invalid surface state.
        InvalidSurfaceState,
        #[allow(clippy::doc_lazy_continuation)]
        /// The client provided an invalid positioner.
        InvalidPositioner,
        #[allow(clippy::doc_lazy_continuation)]
        /// The client didn’t respond to a ping event in time.
        Unresponsive,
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
                1 => Error::DefunctSurfaces,
                2 => Error::NotTheTopmostPopup,
                3 => Error::InvalidPopupParent,
                4 => Error::InvalidSurfaceState,
                5 => Error::InvalidPositioner,
                6 => Error::Unresponsive,
                other => Error::Other(other as i64),
            }
        }
        fn to_repr(&self) -> u32 {
            match self {
                Error::Role => 0,
                Error::DefunctSurfaces => 1,
                Error::NotTheTopmostPopup => 2,
                Error::InvalidPopupParent => 3,
                Error::InvalidSurfaceState => 4,
                Error::InvalidPositioner => 5,
                Error::Unresponsive => 6,
                Error::Other(other) => *other as u32,
            }
        }
    }
    impl ::cosplay_codec::Enumeration<i32> for Error {
        fn from_repr(repr: i32) -> Self {
            #[allow(clippy::match_single_binding)]
            match repr {
                0 => Error::Role,
                1 => Error::DefunctSurfaces,
                2 => Error::NotTheTopmostPopup,
                3 => Error::InvalidPopupParent,
                4 => Error::InvalidSurfaceState,
                5 => Error::InvalidPositioner,
                6 => Error::Unresponsive,
                other => Error::Other(other as i64),
            }
        }
        fn to_repr(&self) -> i32 {
            match self {
                Error::Role => 0,
                Error::DefunctSurfaces => 1,
                Error::NotTheTopmostPopup => 2,
                Error::InvalidPopupParent => 3,
                Error::InvalidSurfaceState => 4,
                Error::InvalidPositioner => 5,
                Error::Unresponsive => 6,
                Error::Other(other) => *other as i32,
            }
        }
    }
}
pub mod xdg_positioner {
    #[allow(clippy::doc_lazy_continuation)]
    /// Child surface positioner.
    ///
    /// The xdg_positioner provides a collection of rules for the placement of a
    /// child surface relative to a parent surface. Rules can be defined to ensure
    /// the child surface remains within the visible area's borders, and to
    /// specify how the child surface changes its position, such as sliding along
    /// an axis, or flipping around a rectangle. These positioner-created rules are
    /// constrained by the requirement that a child surface must intersect with or
    /// be at least partially adjacent to its parent surface.
    ///
    /// See the various requests for details about possible rules.
    ///
    /// At the time of the request, the compositor makes a copy of the rules
    /// specified by the xdg_positioner. Thus, after the request is complete the
    /// xdg_positioner object can be destroyed or reused; further changes to the
    /// object will have no effect on previous usages.
    ///
    /// For an xdg_positioner object to be considered complete, it must have a
    /// non-zero size set by set_size, and a non-zero anchor rectangle set by
    /// set_anchor_rect. Passing an incomplete xdg_positioner object when
    /// positioning a surface raises an invalid_positioner error.
    pub struct XdgPositioner;
    impl ::cosplay_codec::Interface for XdgPositioner {
        const NAME: &str = "xdg_positioner";
        const VERSION: u32 = 7u32;
        const FROZEN: bool = false;
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Destroy the xdg_positioner object.
    ///
    /// Notify the compositor that the xdg_positioner will no longer be used.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Destroy;
    impl ::cosplay_codec::Message for Destroy {
        type Interface = XdgPositioner;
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
    impl ::cosplay_codec::ReleaseRequest for XdgPositioner {
        type Message = Destroy;
        fn message() -> Self::Message {
            Destroy
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Set the size of the to-be positioned rectangle.
    ///
    /// Set the size of the surface that is to be positioned with the positioner
    /// object. The size is in surface-local coordinates and corresponds to the
    /// window geometry. See xdg_surface.set_window_geometry.
    ///
    /// If a zero or negative size is set the invalid_input error is raised.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct SetSize {
        #[allow(clippy::doc_lazy_continuation)]
        /// Width of positioned rectangle.
        pub width: i32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Height of positioned rectangle.
        pub height: i32,
    }
    impl ::cosplay_codec::Message for SetSize {
        type Interface = XdgPositioner;
        const OP_CODE: u16 = 1u16;
        const NAME: &str = "set_size";
    }
    impl ::cosplay_codec::EncodeMessage for SetSize {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.width, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.height, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for SetSize {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                width: ::cosplay_codec::ParseArgument::parse(_bag)?,
                height: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Set the anchor rectangle within the parent surface.
    ///
    /// Specify the anchor rectangle within the parent surface that the child
    /// surface will be placed relative to. The rectangle is relative to the
    /// window geometry as defined by xdg_surface.set_window_geometry of the
    /// parent surface.
    ///
    /// When the xdg_positioner object is used to position a child surface, the
    /// anchor rectangle may not extend outside the window geometry of the
    /// positioned child's parent surface.
    ///
    /// If a negative size is set the invalid_input error is raised.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct SetAnchorRect {
        #[allow(clippy::doc_lazy_continuation)]
        /// X position of anchor rectangle.
        pub x: i32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Y position of anchor rectangle.
        pub y: i32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Width of anchor rectangle.
        pub width: i32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Height of anchor rectangle.
        pub height: i32,
    }
    impl ::cosplay_codec::Message for SetAnchorRect {
        type Interface = XdgPositioner;
        const OP_CODE: u16 = 2u16;
        const NAME: &str = "set_anchor_rect";
    }
    impl ::cosplay_codec::EncodeMessage for SetAnchorRect {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.x, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.y, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.width, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.height, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for SetAnchorRect {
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
    /// Set anchor rectangle anchor.
    ///
    /// Defines the anchor point for the anchor rectangle. The specified anchor
    /// is used to derive an anchor point that the child surface will be
    /// positioned relative to. If a corner anchor is set (e.g. 'top_left' or
    /// 'bottom_right'), the anchor point will be at the specified corner;
    /// otherwise, the derived anchor point will be centered on the specified
    /// edge, or in the center of the anchor rectangle if no edge is specified.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct SetAnchor {
        #[allow(clippy::doc_lazy_continuation)]
        /// Anchor point.
        pub anchor: ::cosplay_codec::EnumArg<Anchor, u32>,
    }
    impl ::cosplay_codec::Message for SetAnchor {
        type Interface = XdgPositioner;
        const OP_CODE: u16 = 3u16;
        const NAME: &str = "set_anchor";
    }
    impl ::cosplay_codec::EncodeMessage for SetAnchor {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.anchor, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for SetAnchor {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                anchor: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Set child surface gravity.
    ///
    /// Defines in what direction a surface should be positioned, relative to
    /// the anchor point of the parent surface. If a corner gravity is
    /// specified (e.g. 'bottom_right' or 'top_left'), then the child surface
    /// will be placed towards the specified gravity; otherwise, the child
    /// surface will be centered over the anchor point on any axis that had no
    /// gravity specified. If the gravity is not in the ‘gravity’ enum, an
    /// invalid_input error is raised.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct SetGravity {
        #[allow(clippy::doc_lazy_continuation)]
        /// Gravity direction.
        pub gravity: ::cosplay_codec::EnumArg<Gravity, u32>,
    }
    impl ::cosplay_codec::Message for SetGravity {
        type Interface = XdgPositioner;
        const OP_CODE: u16 = 4u16;
        const NAME: &str = "set_gravity";
    }
    impl ::cosplay_codec::EncodeMessage for SetGravity {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.gravity, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for SetGravity {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                gravity: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Set the adjustment to be done when constrained.
    ///
    /// Specify how the window should be positioned if the originally intended
    /// position caused the surface to be constrained, meaning at least
    /// partially outside positioning boundaries set by the compositor. The
    /// adjustment is set by constructing a bitmask describing the adjustment to
    /// be made when the surface is constrained on that axis.
    ///
    /// If no bit for one axis is set, the compositor will assume that the child
    /// surface should not change its position on that axis when constrained.
    ///
    /// If more than one bit for one axis is set, the order of how adjustments
    /// are applied is specified in the corresponding adjustment descriptions.
    ///
    /// The default adjustment is none.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct SetConstraintAdjustment {
        #[allow(clippy::doc_lazy_continuation)]
        /// Bit mask of constraint adjustments.
        pub constraint_adjustment: ::cosplay_codec::EnumArg<ConstraintAdjustment, u32>,
    }
    impl ::cosplay_codec::Message for SetConstraintAdjustment {
        type Interface = XdgPositioner;
        const OP_CODE: u16 = 5u16;
        const NAME: &str = "set_constraint_adjustment";
    }
    impl ::cosplay_codec::EncodeMessage for SetConstraintAdjustment {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.constraint_adjustment, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for SetConstraintAdjustment {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                constraint_adjustment: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Set surface position offset.
    ///
    /// Specify the surface position offset relative to the position of the
    /// anchor on the anchor rectangle and the anchor on the surface. For
    /// example if the anchor of the anchor rectangle is at (x, y), the surface
    /// has the gravity bottom|right, and the offset is (ox, oy), the calculated
    /// surface position will be (x + ox, y + oy). The offset position of the
    /// surface is the one used for constraint testing. See
    /// set_constraint_adjustment.
    ///
    /// An example use case is placing a popup menu on top of a user interface
    /// element, while aligning the user interface element of the parent surface
    /// with some user interface element placed somewhere in the popup surface.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct SetOffset {
        #[allow(clippy::doc_lazy_continuation)]
        /// Surface position x offset.
        pub x: i32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Surface position y offset.
        pub y: i32,
    }
    impl ::cosplay_codec::Message for SetOffset {
        type Interface = XdgPositioner;
        const OP_CODE: u16 = 6u16;
        const NAME: &str = "set_offset";
    }
    impl ::cosplay_codec::EncodeMessage for SetOffset {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.x, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.y, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for SetOffset {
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
    /// Continuously reconstrain the surface.
    ///
    /// When set reactive, the surface is reconstrained if the conditions used
    /// for constraining changed, e.g. the parent window moved.
    ///
    /// If the conditions changed and the popup was reconstrained, an
    /// xdg_popup.configure event is sent with updated geometry, followed by an
    /// xdg_surface.configure event.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct SetReactive;
    impl ::cosplay_codec::Message for SetReactive {
        type Interface = XdgPositioner;
        const OP_CODE: u16 = 7u16;
        const NAME: &str = "set_reactive";
    }
    impl ::cosplay_codec::EncodeMessage for SetReactive {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {}
    }
    impl ::cosplay_codec::DecodeMessage for SetReactive {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self)
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Set parent size.
    ///
    /// Set the parent window geometry the compositor should use when
    /// positioning the popup. The compositor may use this information to
    /// determine the future state the popup should be constrained using. If
    /// this doesn't match the dimension of the parent the popup is eventually
    /// positioned against, the behavior is undefined.
    ///
    /// The arguments are given in the surface-local coordinate space.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct SetParentSize {
        #[allow(clippy::doc_lazy_continuation)]
        /// Future window geometry width of parent.
        pub parent_width: i32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Future window geometry height of parent.
        pub parent_height: i32,
    }
    impl ::cosplay_codec::Message for SetParentSize {
        type Interface = XdgPositioner;
        const OP_CODE: u16 = 8u16;
        const NAME: &str = "set_parent_size";
    }
    impl ::cosplay_codec::EncodeMessage for SetParentSize {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.parent_width, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.parent_height, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for SetParentSize {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                parent_width: ::cosplay_codec::ParseArgument::parse(_bag)?,
                parent_height: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Set parent configure this is a response to.
    ///
    /// Set the serial of an xdg_surface.configure event this positioner will be
    /// used in response to. The compositor may use this information together
    /// with set_parent_size to determine what future state the popup should be
    /// constrained using.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct SetParentConfigure {
        #[allow(clippy::doc_lazy_continuation)]
        /// Serial of parent configure event.
        pub serial: u32,
    }
    impl ::cosplay_codec::Message for SetParentConfigure {
        type Interface = XdgPositioner;
        const OP_CODE: u16 = 9u16;
        const NAME: &str = "set_parent_configure";
    }
    impl ::cosplay_codec::EncodeMessage for SetParentConfigure {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.serial, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for SetParentConfigure {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                serial: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[derive(Debug)]
    pub enum XdgPositionerRequest {
        Destroy(Destroy),
        SetSize(SetSize),
        SetAnchorRect(SetAnchorRect),
        SetAnchor(SetAnchor),
        SetGravity(SetGravity),
        SetConstraintAdjustment(SetConstraintAdjustment),
        SetOffset(SetOffset),
        SetReactive(SetReactive),
        SetParentSize(SetParentSize),
        SetParentConfigure(SetParentConfigure),
    }
    impl ::cosplay_codec::Inbound<::cosplay_codec::Request> for XdgPositioner {
        type Enum = XdgPositionerRequest;
        fn from_opaque(
            message: ::cosplay_codec::OpaqueMessage,
        ) -> Result<Self::Enum, ::cosplay_codec::IntoInboundError> {
            #[allow(clippy::match_single_binding)]
            match message.opcode() {
                <Destroy as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(XdgPositionerRequest::Destroy)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<Destroy>,
                        )
                }
                <SetSize as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(XdgPositionerRequest::SetSize)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<SetSize>,
                        )
                }
                <SetAnchorRect as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(XdgPositionerRequest::SetAnchorRect)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<
                                SetAnchorRect,
                            >,
                        )
                }
                <SetAnchor as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(XdgPositionerRequest::SetAnchor)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<SetAnchor>,
                        )
                }
                <SetGravity as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(XdgPositionerRequest::SetGravity)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<SetGravity>,
                        )
                }
                <SetConstraintAdjustment as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(XdgPositionerRequest::SetConstraintAdjustment)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<
                                SetConstraintAdjustment,
                            >,
                        )
                }
                <SetOffset as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(XdgPositionerRequest::SetOffset)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<SetOffset>,
                        )
                }
                <SetReactive as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(XdgPositionerRequest::SetReactive)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<SetReactive>,
                        )
                }
                <SetParentSize as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(XdgPositionerRequest::SetParentSize)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<
                                SetParentSize,
                            >,
                        )
                }
                <SetParentConfigure as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(XdgPositionerRequest::SetParentConfigure)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<
                                SetParentConfigure,
                            >,
                        )
                }
                _ => Err(::cosplay_codec::IntoInboundError::UnknownOpcode(message)),
            }
        }
    }
    #[derive(Debug)]
    pub enum XdgPositionerEvent {}
    impl ::cosplay_codec::Inbound<::cosplay_codec::Event> for XdgPositioner {
        type Enum = XdgPositionerEvent;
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
        /// Invalid input provided.
        InvalidInput,
        /// Fallback variant for undocumented entry values.
        ///
        /// Stored as an i64 to accommodate for both i32 and u32 reprs.
        Other(i64),
    }
    impl ::cosplay_codec::Enumeration<u32> for Error {
        fn from_repr(repr: u32) -> Self {
            #[allow(clippy::match_single_binding)]
            match repr {
                0 => Error::InvalidInput,
                other => Error::Other(other as i64),
            }
        }
        fn to_repr(&self) -> u32 {
            match self {
                Error::InvalidInput => 0,
                Error::Other(other) => *other as u32,
            }
        }
    }
    impl ::cosplay_codec::Enumeration<i32> for Error {
        fn from_repr(repr: i32) -> Self {
            #[allow(clippy::match_single_binding)]
            match repr {
                0 => Error::InvalidInput,
                other => Error::Other(other as i64),
            }
        }
        fn to_repr(&self) -> i32 {
            match self {
                Error::InvalidInput => 0,
                Error::Other(other) => *other as i32,
            }
        }
    }
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum Anchor {
        #[allow(clippy::doc_lazy_continuation)]
        None,
        #[allow(clippy::doc_lazy_continuation)]
        Top,
        #[allow(clippy::doc_lazy_continuation)]
        Bottom,
        #[allow(clippy::doc_lazy_continuation)]
        Left,
        #[allow(clippy::doc_lazy_continuation)]
        Right,
        #[allow(clippy::doc_lazy_continuation)]
        TopLeft,
        #[allow(clippy::doc_lazy_continuation)]
        BottomLeft,
        #[allow(clippy::doc_lazy_continuation)]
        TopRight,
        #[allow(clippy::doc_lazy_continuation)]
        BottomRight,
        /// Fallback variant for undocumented entry values.
        ///
        /// Stored as an i64 to accommodate for both i32 and u32 reprs.
        Other(i64),
    }
    impl ::cosplay_codec::Enumeration<u32> for Anchor {
        fn from_repr(repr: u32) -> Self {
            #[allow(clippy::match_single_binding)]
            match repr {
                0 => Anchor::None,
                1 => Anchor::Top,
                2 => Anchor::Bottom,
                3 => Anchor::Left,
                4 => Anchor::Right,
                5 => Anchor::TopLeft,
                6 => Anchor::BottomLeft,
                7 => Anchor::TopRight,
                8 => Anchor::BottomRight,
                other => Anchor::Other(other as i64),
            }
        }
        fn to_repr(&self) -> u32 {
            match self {
                Anchor::None => 0,
                Anchor::Top => 1,
                Anchor::Bottom => 2,
                Anchor::Left => 3,
                Anchor::Right => 4,
                Anchor::TopLeft => 5,
                Anchor::BottomLeft => 6,
                Anchor::TopRight => 7,
                Anchor::BottomRight => 8,
                Anchor::Other(other) => *other as u32,
            }
        }
    }
    impl ::cosplay_codec::Enumeration<i32> for Anchor {
        fn from_repr(repr: i32) -> Self {
            #[allow(clippy::match_single_binding)]
            match repr {
                0 => Anchor::None,
                1 => Anchor::Top,
                2 => Anchor::Bottom,
                3 => Anchor::Left,
                4 => Anchor::Right,
                5 => Anchor::TopLeft,
                6 => Anchor::BottomLeft,
                7 => Anchor::TopRight,
                8 => Anchor::BottomRight,
                other => Anchor::Other(other as i64),
            }
        }
        fn to_repr(&self) -> i32 {
            match self {
                Anchor::None => 0,
                Anchor::Top => 1,
                Anchor::Bottom => 2,
                Anchor::Left => 3,
                Anchor::Right => 4,
                Anchor::TopLeft => 5,
                Anchor::BottomLeft => 6,
                Anchor::TopRight => 7,
                Anchor::BottomRight => 8,
                Anchor::Other(other) => *other as i32,
            }
        }
    }
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum Gravity {
        #[allow(clippy::doc_lazy_continuation)]
        None,
        #[allow(clippy::doc_lazy_continuation)]
        Top,
        #[allow(clippy::doc_lazy_continuation)]
        Bottom,
        #[allow(clippy::doc_lazy_continuation)]
        Left,
        #[allow(clippy::doc_lazy_continuation)]
        Right,
        #[allow(clippy::doc_lazy_continuation)]
        TopLeft,
        #[allow(clippy::doc_lazy_continuation)]
        BottomLeft,
        #[allow(clippy::doc_lazy_continuation)]
        TopRight,
        #[allow(clippy::doc_lazy_continuation)]
        BottomRight,
        /// Fallback variant for undocumented entry values.
        ///
        /// Stored as an i64 to accommodate for both i32 and u32 reprs.
        Other(i64),
    }
    impl ::cosplay_codec::Enumeration<u32> for Gravity {
        fn from_repr(repr: u32) -> Self {
            #[allow(clippy::match_single_binding)]
            match repr {
                0 => Gravity::None,
                1 => Gravity::Top,
                2 => Gravity::Bottom,
                3 => Gravity::Left,
                4 => Gravity::Right,
                5 => Gravity::TopLeft,
                6 => Gravity::BottomLeft,
                7 => Gravity::TopRight,
                8 => Gravity::BottomRight,
                other => Gravity::Other(other as i64),
            }
        }
        fn to_repr(&self) -> u32 {
            match self {
                Gravity::None => 0,
                Gravity::Top => 1,
                Gravity::Bottom => 2,
                Gravity::Left => 3,
                Gravity::Right => 4,
                Gravity::TopLeft => 5,
                Gravity::BottomLeft => 6,
                Gravity::TopRight => 7,
                Gravity::BottomRight => 8,
                Gravity::Other(other) => *other as u32,
            }
        }
    }
    impl ::cosplay_codec::Enumeration<i32> for Gravity {
        fn from_repr(repr: i32) -> Self {
            #[allow(clippy::match_single_binding)]
            match repr {
                0 => Gravity::None,
                1 => Gravity::Top,
                2 => Gravity::Bottom,
                3 => Gravity::Left,
                4 => Gravity::Right,
                5 => Gravity::TopLeft,
                6 => Gravity::BottomLeft,
                7 => Gravity::TopRight,
                8 => Gravity::BottomRight,
                other => Gravity::Other(other as i64),
            }
        }
        fn to_repr(&self) -> i32 {
            match self {
                Gravity::None => 0,
                Gravity::Top => 1,
                Gravity::Bottom => 2,
                Gravity::Left => 3,
                Gravity::Right => 4,
                Gravity::TopLeft => 5,
                Gravity::BottomLeft => 6,
                Gravity::TopRight => 7,
                Gravity::BottomRight => 8,
                Gravity::Other(other) => *other as i32,
            }
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Constraint adjustments.
    ///
    /// The constraint adjustment value define ways the compositor will adjust
    /// the position of the surface, if the unadjusted position would result
    /// in the surface being partly constrained.
    ///
    /// Whether a surface is considered 'constrained' is left to the compositor
    /// to determine. For example, the surface may be partly outside the
    /// compositor's defined 'work area', thus necessitating the child surface's
    /// position be adjusted until it is entirely inside the work area.
    ///
    /// The adjustments can be combined, according to a defined precedence: 1)
    /// Flip, 2) Slide, 3) Resize.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct ConstraintAdjustment(u32);
    impl ConstraintAdjustment {
        #[allow(clippy::doc_lazy_continuation)]
        /// Don't move the child surface when constrained.
        ///
        /// Don't alter the surface position even if it is constrained on some
        /// axis, for example partially outside the edge of an output.
        pub const NONE: ConstraintAdjustment = ConstraintAdjustment(0);
        #[allow(clippy::doc_lazy_continuation)]
        /// Move along the x axis until unconstrained.
        ///
        /// Slide the surface along the x axis until it is no longer constrained.
        ///
        /// First try to slide towards the direction of the gravity on the x axis
        /// until either the edge in the opposite direction of the gravity is
        /// unconstrained or the edge in the direction of the gravity is
        /// constrained.
        ///
        /// Then try to slide towards the opposite direction of the gravity on the
        /// x axis until either the edge in the direction of the gravity is
        /// unconstrained or the edge in the opposite direction of the gravity is
        /// constrained.
        pub const SLIDE_X: ConstraintAdjustment = ConstraintAdjustment(1);
        #[allow(clippy::doc_lazy_continuation)]
        /// Move along the y axis until unconstrained.
        ///
        /// Slide the surface along the y axis until it is no longer constrained.
        ///
        /// First try to slide towards the direction of the gravity on the y axis
        /// until either the edge in the opposite direction of the gravity is
        /// unconstrained or the edge in the direction of the gravity is
        /// constrained.
        ///
        /// Then try to slide towards the opposite direction of the gravity on the
        /// y axis until either the edge in the direction of the gravity is
        /// unconstrained or the edge in the opposite direction of the gravity is
        /// constrained.
        pub const SLIDE_Y: ConstraintAdjustment = ConstraintAdjustment(2);
        #[allow(clippy::doc_lazy_continuation)]
        /// Invert the anchor and gravity on the x axis.
        ///
        /// Invert the anchor and gravity on the x axis if the surface is
        /// constrained on the x axis. For example, if the left edge of the
        /// surface is constrained, the gravity is 'left' and the anchor is
        /// 'left', change the gravity to 'right' and the anchor to 'right'.
        ///
        /// If the adjusted position also ends up being constrained, the resulting
        /// position of the flip_x adjustment will be the one before the
        /// adjustment.
        pub const FLIP_X: ConstraintAdjustment = ConstraintAdjustment(4);
        #[allow(clippy::doc_lazy_continuation)]
        /// Invert the anchor and gravity on the y axis.
        ///
        /// Invert the anchor and gravity on the y axis if the surface is
        /// constrained on the y axis. For example, if the bottom edge of the
        /// surface is constrained, the gravity is 'bottom' and the anchor is
        /// 'bottom', change the gravity to 'top' and the anchor to 'top'.
        ///
        /// The adjusted position is calculated given the original anchor
        /// rectangle and offset, but with the new flipped anchor and gravity
        /// values.
        ///
        /// If the adjusted position also ends up being constrained, the resulting
        /// position of the flip_y adjustment will be the one before the
        /// adjustment.
        pub const FLIP_Y: ConstraintAdjustment = ConstraintAdjustment(8);
        #[allow(clippy::doc_lazy_continuation)]
        /// Horizontally resize the surface.
        ///
        /// Resize the surface horizontally so that it is completely
        /// unconstrained.
        pub const RESIZE_X: ConstraintAdjustment = ConstraintAdjustment(16);
        #[allow(clippy::doc_lazy_continuation)]
        /// Vertically resize the surface.
        ///
        /// Resize the surface vertically so that it is completely unconstrained.
        pub const RESIZE_Y: ConstraintAdjustment = ConstraintAdjustment(32);
        /// Create an empty instance with its internal value set to zero.
        pub const fn empty() -> Self {
            ConstraintAdjustment(0)
        }
        /// Get the internal bitfield value.
        pub const fn bits(&self) -> u32 {
            self.0
        }
        pub const fn contains(&self, other: Self) -> bool {
            (self.0 & other.0) == other.0
        }
    }
    impl ::std::ops::BitOr for ConstraintAdjustment {
        type Output = Self;
        fn bitor(self, rhs: Self) -> Self {
            ConstraintAdjustment(self.0 | rhs.0)
        }
    }
    impl ::std::ops::BitAnd for ConstraintAdjustment {
        type Output = Self;
        fn bitand(self, rhs: Self) -> Self {
            ConstraintAdjustment(self.0 & rhs.0)
        }
    }
    impl ::std::ops::Sub for ConstraintAdjustment {
        type Output = Self;
        fn sub(self, rhs: Self) -> Self {
            ConstraintAdjustment(self.0 & !rhs.0)
        }
    }
    impl ::cosplay_codec::Enumeration<u32> for ConstraintAdjustment {
        fn from_repr(repr: u32) -> Self {
            Self(repr)
        }
        fn to_repr(&self) -> u32 {
            self.0
        }
    }
}
pub mod xdg_surface {
    #[allow(clippy::doc_lazy_continuation)]
    /// Desktop user interface surface base interface.
    ///
    /// An interface that may be implemented by a wl_surface, for
    /// implementations that provide a desktop-style user interface.
    ///
    /// It provides a base set of functionality required to construct user
    /// interface elements requiring management by the compositor, such as
    /// toplevel windows, menus, etc. The types of functionality are split into
    /// xdg_surface roles.
    ///
    /// Creating an xdg_surface does not set the role for a wl_surface. In order
    /// to map an xdg_surface, the client must create a role-specific object
    /// using, e.g., get_toplevel, get_popup. The wl_surface for any given
    /// xdg_surface can have at most one role, and may not be assigned any role
    /// not based on xdg_surface.
    ///
    /// A role must be assigned before any other requests are made to the
    /// xdg_surface object.
    ///
    /// The client must call wl_surface.commit on the corresponding wl_surface
    /// for the xdg_surface state to take effect.
    ///
    /// Creating an xdg_surface from a wl_surface which has a buffer attached or
    /// committed is a client error, and any attempts by a client to attach or
    /// manipulate a buffer prior to the first xdg_surface.configure call must
    /// also be treated as errors.
    ///
    /// After creating a role-specific object and setting it up (e.g. by sending
    /// the title, app ID, size constraints, parent, etc), the client must
    /// perform an initial commit without any buffer attached. The compositor
    /// will reply with initial wl_surface state such as
    /// wl_surface.preferred_buffer_scale followed by an xdg_surface.configure
    /// event. The client must acknowledge it and is then allowed to attach a
    /// buffer to map the surface.
    ///
    /// Mapping an xdg_surface-based role surface is defined as making it
    /// possible for the surface to be shown by the compositor. Note that
    /// a mapped surface is not guaranteed to be visible once it is mapped.
    ///
    /// For an xdg_surface to be mapped by the compositor, the following
    /// conditions must be met:
    /// (1) the client has assigned an xdg_surface-based role to the surface
    /// (2) the client has set and committed the xdg_surface state and the
    /// role-dependent state to the surface
    /// (3) the client has committed a buffer to the surface
    ///
    /// A newly-unmapped surface is considered to have met condition (1) out
    /// of the 3 required conditions for mapping a surface if its role surface
    /// has not been destroyed, i.e. the client must perform the initial commit
    /// again before attaching a buffer.
    pub struct XdgSurface;
    impl ::cosplay_codec::Interface for XdgSurface {
        const NAME: &str = "xdg_surface";
        const VERSION: u32 = 7u32;
        const FROZEN: bool = false;
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Destroy the xdg_surface.
    ///
    /// Destroy the xdg_surface object. An xdg_surface must only be destroyed
    /// after its role object has been destroyed, otherwise
    /// a defunct_role_object error is raised.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Destroy;
    impl ::cosplay_codec::Message for Destroy {
        type Interface = XdgSurface;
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
    impl ::cosplay_codec::ReleaseRequest for XdgSurface {
        type Message = Destroy;
        fn message() -> Self::Message {
            Destroy
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Assign the xdg_toplevel surface role.
    ///
    /// This creates an xdg_toplevel object for the given xdg_surface and gives
    /// the associated wl_surface the xdg_toplevel role.
    ///
    /// See the documentation of xdg_toplevel for more details about what an
    /// xdg_toplevel is and how it is used.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct GetToplevel {
        #[allow(clippy::doc_lazy_continuation)]
        pub id: ::cosplay_codec::ObjectId<crate::xdg_toplevel::XdgToplevel>,
    }
    impl ::cosplay_codec::Message for GetToplevel {
        type Interface = XdgSurface;
        const OP_CODE: u16 = 1u16;
        const NAME: &str = "get_toplevel";
    }
    impl ::cosplay_codec::EncodeMessage for GetToplevel {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.id, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for GetToplevel {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                id: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Assign the xdg_popup surface role.
    ///
    /// This creates an xdg_popup object for the given xdg_surface and gives
    /// the associated wl_surface the xdg_popup role.
    ///
    /// If null is passed as a parent, a parent surface must be specified using
    /// some other protocol, before committing the initial state.
    ///
    /// See the documentation of xdg_popup for more details about what an
    /// xdg_popup is and how it is used.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct GetPopup {
        #[allow(clippy::doc_lazy_continuation)]
        pub id: ::cosplay_codec::ObjectId<crate::xdg_popup::XdgPopup>,
        #[allow(clippy::doc_lazy_continuation)]
        /// Parent surface for this popup.
        pub parent: ::std::option::Option<
            ::cosplay_codec::ObjectId<crate::xdg_surface::XdgSurface>,
        >,
        #[allow(clippy::doc_lazy_continuation)]
        /// Positioner for this popup.
        pub positioner: ::cosplay_codec::ObjectId<crate::xdg_positioner::XdgPositioner>,
    }
    impl ::cosplay_codec::Message for GetPopup {
        type Interface = XdgSurface;
        const OP_CODE: u16 = 2u16;
        const NAME: &str = "get_popup";
    }
    impl ::cosplay_codec::EncodeMessage for GetPopup {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.id, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.parent, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.positioner, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for GetPopup {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                id: ::cosplay_codec::ParseArgument::parse(_bag)?,
                parent: ::cosplay_codec::ParseArgument::parse(_bag)?,
                positioner: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Set the new window geometry.
    ///
    /// The window geometry of a surface is its "visible bounds" from the
    /// user's perspective. Client-side decorations often have invisible
    /// portions like drop-shadows which should be ignored for the
    /// purposes of aligning, placing and constraining windows. Note that
    /// in some situations, compositors may clip rendering to the window
    /// geometry, so the client should avoid putting functional elements
    /// outside of it.
    ///
    /// The window geometry is double-buffered state, see wl_surface.commit.
    ///
    /// When maintaining a position, the compositor should treat the (x, y)
    /// coordinate of the window geometry as the top left corner of the window.
    /// A client changing the (x, y) window geometry coordinate should in
    /// general not alter the position of the window.
    ///
    /// Once the window geometry of the surface is set, it is not possible to
    /// unset it, and it will remain the same until set_window_geometry is
    /// called again, even if a new subsurface or buffer is attached.
    ///
    /// If never set, the value is the full bounds of the surface,
    /// including any subsurfaces. This updates dynamically on every
    /// commit. This unset is meant for extremely simple clients.
    ///
    /// The arguments are given in the surface-local coordinate space of
    /// the wl_surface associated with this xdg_surface, and may extend outside
    /// of the wl_surface itself to mark parts of the subsurface tree as part of
    /// the window geometry.
    ///
    /// When applied, the effective window geometry will be the set window
    /// geometry clamped to the bounding rectangle of the combined
    /// geometry of the surface of the xdg_surface and the associated
    /// subsurfaces.
    ///
    /// The effective geometry will not be recalculated unless a new call to
    /// set_window_geometry is done and the new pending surface state is
    /// subsequently applied.
    ///
    /// The width and height of the effective window geometry must be
    /// greater than zero. Setting an invalid size will raise an
    /// invalid_size error.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct SetWindowGeometry {
        #[allow(clippy::doc_lazy_continuation)]
        /// X coordinate of the top-left corner of the window inside this surface.
        pub x: i32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Y coordinate of the top-left corner of the window inside this surface.
        pub y: i32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Width of the window.
        pub width: i32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Height of the window.
        pub height: i32,
    }
    impl ::cosplay_codec::Message for SetWindowGeometry {
        type Interface = XdgSurface;
        const OP_CODE: u16 = 3u16;
        const NAME: &str = "set_window_geometry";
    }
    impl ::cosplay_codec::EncodeMessage for SetWindowGeometry {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.x, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.y, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.width, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.height, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for SetWindowGeometry {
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
    /// Ack a configure event.
    ///
    /// When a configure event is received, if a client commits the
    /// surface in response to the configure event, then the client
    /// must make an ack_configure request sometime before the commit
    /// request, passing along the serial of the configure event.
    ///
    /// For instance, for toplevel surfaces the compositor might use this
    /// information to move a surface to the top left only when the client has
    /// drawn itself for the maximized or fullscreen state.
    ///
    /// If the client receives multiple configure events before it
    /// can respond to one, it only has to ack the last configure event.
    /// Acking a configure event that was never sent raises an invalid_serial
    /// error.
    ///
    /// A client is not required to commit immediately after sending
    /// an ack_configure request - it may even ack_configure several times
    /// before its next surface commit.
    ///
    /// A client may send multiple ack_configure requests before committing, but
    /// only the last request sent before a commit indicates which configure
    /// event the client really is responding to.
    ///
    /// Sending an ack_configure request consumes the serial number sent with
    /// the request, as well as serial numbers sent by all configure events
    /// sent on this xdg_surface prior to the configure event referenced by
    /// the committed serial.
    ///
    /// It is an error to issue multiple ack_configure requests referencing a
    /// serial from the same configure event, or to issue an ack_configure
    /// request referencing a serial from a configure event issued before the
    /// event identified by the last ack_configure request for the same
    /// xdg_surface. Doing so will raise an invalid_serial error.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct AckConfigure {
        #[allow(clippy::doc_lazy_continuation)]
        /// The serial from the configure event.
        pub serial: u32,
    }
    impl ::cosplay_codec::Message for AckConfigure {
        type Interface = XdgSurface;
        const OP_CODE: u16 = 4u16;
        const NAME: &str = "ack_configure";
    }
    impl ::cosplay_codec::EncodeMessage for AckConfigure {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.serial, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for AckConfigure {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                serial: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[derive(Debug)]
    pub enum XdgSurfaceRequest {
        Destroy(Destroy),
        GetToplevel(GetToplevel),
        GetPopup(GetPopup),
        SetWindowGeometry(SetWindowGeometry),
        AckConfigure(AckConfigure),
    }
    impl ::cosplay_codec::Inbound<::cosplay_codec::Request> for XdgSurface {
        type Enum = XdgSurfaceRequest;
        fn from_opaque(
            message: ::cosplay_codec::OpaqueMessage,
        ) -> Result<Self::Enum, ::cosplay_codec::IntoInboundError> {
            #[allow(clippy::match_single_binding)]
            match message.opcode() {
                <Destroy as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(XdgSurfaceRequest::Destroy)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<Destroy>,
                        )
                }
                <GetToplevel as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(XdgSurfaceRequest::GetToplevel)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<GetToplevel>,
                        )
                }
                <GetPopup as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(XdgSurfaceRequest::GetPopup)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<GetPopup>,
                        )
                }
                <SetWindowGeometry as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(XdgSurfaceRequest::SetWindowGeometry)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<
                                SetWindowGeometry,
                            >,
                        )
                }
                <AckConfigure as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(XdgSurfaceRequest::AckConfigure)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<
                                AckConfigure,
                            >,
                        )
                }
                _ => Err(::cosplay_codec::IntoInboundError::UnknownOpcode(message)),
            }
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Suggest a surface change.
    ///
    /// The configure event marks the end of a configure sequence. A configure
    /// sequence is a set of one or more events configuring the state of the
    /// xdg_surface, including the final xdg_surface.configure event.
    ///
    /// Where applicable, xdg_surface surface roles will during a configure
    /// sequence extend this event as a latched state sent as events before the
    /// xdg_surface.configure event. Such events should be considered to make up
    /// a set of atomically applied configuration states, where the
    /// xdg_surface.configure commits the accumulated state.
    ///
    /// Clients should arrange their surface for the new states, and then send
    /// an ack_configure request with the serial sent in this configure event at
    /// some point before committing the new surface.
    ///
    /// If the client receives multiple configure events before it can respond
    /// to one, it is free to discard all but the last event it received.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Configure {
        #[allow(clippy::doc_lazy_continuation)]
        /// Serial of the configure event.
        pub serial: u32,
    }
    impl ::cosplay_codec::Message for Configure {
        type Interface = XdgSurface;
        const OP_CODE: u16 = 0u16;
        const NAME: &str = "configure";
    }
    impl ::cosplay_codec::EncodeMessage for Configure {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.serial, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for Configure {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                serial: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[derive(Debug)]
    pub enum XdgSurfaceEvent {
        Configure(Configure),
    }
    impl ::cosplay_codec::Inbound<::cosplay_codec::Event> for XdgSurface {
        type Enum = XdgSurfaceEvent;
        fn from_opaque(
            message: ::cosplay_codec::OpaqueMessage,
        ) -> Result<Self::Enum, ::cosplay_codec::IntoInboundError> {
            #[allow(clippy::match_single_binding)]
            match message.opcode() {
                <Configure as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(XdgSurfaceEvent::Configure)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<Configure>,
                        )
                }
                _ => Err(::cosplay_codec::IntoInboundError::UnknownOpcode(message)),
            }
        }
    }
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum Error {
        #[allow(clippy::doc_lazy_continuation)]
        /// Surface was not fully constructed.
        NotConstructed,
        #[allow(clippy::doc_lazy_continuation)]
        /// Surface was already constructed.
        AlreadyConstructed,
        #[allow(clippy::doc_lazy_continuation)]
        /// Attaching a buffer to an unconfigured surface.
        UnconfiguredBuffer,
        #[allow(clippy::doc_lazy_continuation)]
        /// Invalid serial number when acking a configure event.
        InvalidSerial,
        #[allow(clippy::doc_lazy_continuation)]
        /// Width or height was zero or negative.
        InvalidSize,
        #[allow(clippy::doc_lazy_continuation)]
        /// Surface was destroyed before its role object.
        DefunctRoleObject,
        /// Fallback variant for undocumented entry values.
        ///
        /// Stored as an i64 to accommodate for both i32 and u32 reprs.
        Other(i64),
    }
    impl ::cosplay_codec::Enumeration<u32> for Error {
        fn from_repr(repr: u32) -> Self {
            #[allow(clippy::match_single_binding)]
            match repr {
                1 => Error::NotConstructed,
                2 => Error::AlreadyConstructed,
                3 => Error::UnconfiguredBuffer,
                4 => Error::InvalidSerial,
                5 => Error::InvalidSize,
                6 => Error::DefunctRoleObject,
                other => Error::Other(other as i64),
            }
        }
        fn to_repr(&self) -> u32 {
            match self {
                Error::NotConstructed => 1,
                Error::AlreadyConstructed => 2,
                Error::UnconfiguredBuffer => 3,
                Error::InvalidSerial => 4,
                Error::InvalidSize => 5,
                Error::DefunctRoleObject => 6,
                Error::Other(other) => *other as u32,
            }
        }
    }
    impl ::cosplay_codec::Enumeration<i32> for Error {
        fn from_repr(repr: i32) -> Self {
            #[allow(clippy::match_single_binding)]
            match repr {
                1 => Error::NotConstructed,
                2 => Error::AlreadyConstructed,
                3 => Error::UnconfiguredBuffer,
                4 => Error::InvalidSerial,
                5 => Error::InvalidSize,
                6 => Error::DefunctRoleObject,
                other => Error::Other(other as i64),
            }
        }
        fn to_repr(&self) -> i32 {
            match self {
                Error::NotConstructed => 1,
                Error::AlreadyConstructed => 2,
                Error::UnconfiguredBuffer => 3,
                Error::InvalidSerial => 4,
                Error::InvalidSize => 5,
                Error::DefunctRoleObject => 6,
                Error::Other(other) => *other as i32,
            }
        }
    }
}
pub mod xdg_toplevel {
    #[allow(clippy::doc_lazy_continuation)]
    /// Toplevel surface.
    ///
    /// This interface defines an xdg_surface role which allows a surface to,
    /// among other things, set window-like properties such as maximize,
    /// fullscreen, and minimize, set application-specific metadata like title and
    /// id, and well as trigger user interactive operations such as interactive
    /// resize and move.
    ///
    /// An xdg_toplevel by default is responsible for providing the full intended
    /// visual representation of the toplevel, which depending on the window
    /// state, may mean things like a title bar, window controls and drop shadow.
    ///
    /// Unmapping an xdg_toplevel means that the surface cannot be shown
    /// by the compositor until it is explicitly mapped again.
    /// All active operations (e.g., move, resize) are canceled and all
    /// attributes (e.g. title, state, stacking, ...) are discarded for
    /// an xdg_toplevel surface when it is unmapped. The xdg_toplevel returns to
    /// the state it had right after xdg_surface.get_toplevel. The client
    /// can re-map the toplevel by performing a commit without any buffer
    /// attached, waiting for a configure event and handling it as usual (see
    /// xdg_surface description).
    ///
    /// Attaching a null buffer to a toplevel unmaps the surface.
    pub struct XdgToplevel;
    impl ::cosplay_codec::Interface for XdgToplevel {
        const NAME: &str = "xdg_toplevel";
        const VERSION: u32 = 7u32;
        const FROZEN: bool = false;
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Destroy the xdg_toplevel.
    ///
    /// This request destroys the role surface and unmaps the surface;
    /// see "Unmapping" behavior in interface section for details.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Destroy;
    impl ::cosplay_codec::Message for Destroy {
        type Interface = XdgToplevel;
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
    impl ::cosplay_codec::ReleaseRequest for XdgToplevel {
        type Message = Destroy;
        fn message() -> Self::Message {
            Destroy
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Set the parent of this surface.
    ///
    /// Set the "parent" of this surface. This surface should be stacked
    /// above the parent surface and all other ancestor surfaces.
    ///
    /// Parent surfaces should be set on dialogs, toolboxes, or other
    /// "auxiliary" surfaces, so that the parent is raised when the dialog
    /// is raised.
    ///
    /// Setting a null parent for a child surface unsets its parent. Setting
    /// a null parent for a surface which currently has no parent is a no-op.
    ///
    /// Only mapped surfaces can have child surfaces. Setting a parent which
    /// is not mapped is equivalent to setting a null parent. If a surface
    /// becomes unmapped, its children's parent is set to the parent of
    /// the now-unmapped surface. If the now-unmapped surface has no parent,
    /// its children's parent is unset. If the now-unmapped surface becomes
    /// mapped again, its parent-child relationship is not restored.
    ///
    /// The parent toplevel must not be one of the child toplevel's
    /// descendants, and the parent must be different from the child toplevel,
    /// otherwise the invalid_parent protocol error is raised.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct SetParent {
        #[allow(clippy::doc_lazy_continuation)]
        /// Parent surface for this surface.
        pub parent: ::std::option::Option<
            ::cosplay_codec::ObjectId<crate::xdg_toplevel::XdgToplevel>,
        >,
    }
    impl ::cosplay_codec::Message for SetParent {
        type Interface = XdgToplevel;
        const OP_CODE: u16 = 1u16;
        const NAME: &str = "set_parent";
    }
    impl ::cosplay_codec::EncodeMessage for SetParent {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.parent, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for SetParent {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                parent: ::cosplay_codec::ParseArgument::parse(_bag)?,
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
        /// Title of the surface.
        pub title: ::std::string::String,
    }
    impl ::cosplay_codec::Message for SetTitle {
        type Interface = XdgToplevel;
        const OP_CODE: u16 = 2u16;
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
    /// Set application ID.
    ///
    /// Set an application identifier for the surface.
    ///
    /// The app ID identifies the general class of applications to which
    /// the surface belongs. The compositor can use this to group multiple
    /// surfaces together, or to determine how to launch a new application.
    ///
    /// For D-Bus activatable applications, the app ID is used as the D-Bus
    /// service name.
    ///
    /// The compositor shell will try to group application surfaces together
    /// by their app ID. As a best practice, it is suggested to select app
    /// ID's that match the basename of the application's .desktop file.
    /// For example, "org.freedesktop.FooViewer" where the .desktop file is
    /// "org.freedesktop.FooViewer.desktop".
    ///
    /// Like other properties, a set_app_id request can be sent after the
    /// xdg_toplevel has been mapped to update the property.
    ///
    /// See the desktop-entry specification [0] for more details on
    /// application identifiers and how they relate to well-known D-Bus
    /// names and .desktop files.
    ///
    /// [0] https://standards.freedesktop.org/desktop-entry-spec/
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct SetAppId {
        #[allow(clippy::doc_lazy_continuation)]
        /// Application identifier surface belongs to.
        pub app_id: ::std::string::String,
    }
    impl ::cosplay_codec::Message for SetAppId {
        type Interface = XdgToplevel;
        const OP_CODE: u16 = 3u16;
        const NAME: &str = "set_app_id";
    }
    impl ::cosplay_codec::EncodeMessage for SetAppId {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.app_id, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for SetAppId {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                app_id: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Show the window menu.
    ///
    /// Clients implementing client-side decorations might want to show
    /// a context menu when right-clicking on the decorations, giving the
    /// user a menu that they can use to maximize or minimize the window.
    ///
    /// This request asks the compositor to pop up such a window menu at
    /// the given position, relative to the local surface coordinates of
    /// the parent surface. There are no guarantees as to what menu items
    /// the window menu contains, or even if a window menu will be drawn
    /// at all.
    ///
    /// This request must be used in response to some sort of user action
    /// like a button press, key press, or touch down event.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct ShowWindowMenu {
        #[allow(clippy::doc_lazy_continuation)]
        /// The wl_seat of the user event.
        pub seat: ::cosplay_codec::ObjectId<cosplay_protocols_wayland::wl_seat::WlSeat>,
        #[allow(clippy::doc_lazy_continuation)]
        /// The serial of the user event.
        pub serial: u32,
        #[allow(clippy::doc_lazy_continuation)]
        /// The x position to pop up the window menu at.
        pub x: i32,
        #[allow(clippy::doc_lazy_continuation)]
        /// The y position to pop up the window menu at.
        pub y: i32,
    }
    impl ::cosplay_codec::Message for ShowWindowMenu {
        type Interface = XdgToplevel;
        const OP_CODE: u16 = 4u16;
        const NAME: &str = "show_window_menu";
    }
    impl ::cosplay_codec::EncodeMessage for ShowWindowMenu {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.seat, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.serial, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.x, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.y, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for ShowWindowMenu {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                seat: ::cosplay_codec::ParseArgument::parse(_bag)?,
                serial: ::cosplay_codec::ParseArgument::parse(_bag)?,
                x: ::cosplay_codec::ParseArgument::parse(_bag)?,
                y: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Start an interactive move.
    ///
    /// Start an interactive, user-driven move of the surface.
    ///
    /// This request must be used in response to some sort of user action
    /// like a button press, key press, or touch down event. The passed
    /// serial is used to determine the type of interactive move (touch,
    /// pointer, etc).
    ///
    /// The server may ignore move requests depending on the state of
    /// the surface (e.g. fullscreen or maximized), or if the passed serial
    /// is no longer valid.
    ///
    /// If triggered, the surface will lose the focus of the device
    /// (wl_pointer, wl_touch, etc) used for the move. It is up to the
    /// compositor to visually indicate that the move is taking place, such as
    /// updating a pointer cursor, during the move. There is no guarantee
    /// that the device focus will return when the move is completed.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Move {
        #[allow(clippy::doc_lazy_continuation)]
        /// The wl_seat of the user event.
        pub seat: ::cosplay_codec::ObjectId<cosplay_protocols_wayland::wl_seat::WlSeat>,
        #[allow(clippy::doc_lazy_continuation)]
        /// The serial of the user event.
        pub serial: u32,
    }
    impl ::cosplay_codec::Message for Move {
        type Interface = XdgToplevel;
        const OP_CODE: u16 = 5u16;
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
    /// Start a user-driven, interactive resize of the surface.
    ///
    /// This request must be used in response to some sort of user action
    /// like a button press, key press, or touch down event. The passed
    /// serial is used to determine the type of interactive resize (touch,
    /// pointer, etc).
    ///
    /// The server may ignore resize requests depending on the state of
    /// the surface (e.g. fullscreen or maximized).
    ///
    /// If triggered, the client will receive configure events with the
    /// "resize" state enum value and the expected sizes. See the "resize"
    /// enum value for more details about what is required. The client
    /// must also acknowledge configure events using "ack_configure". After
    /// the resize is completed, the client will receive another "configure"
    /// event without the resize state.
    ///
    /// If triggered, the surface also will lose the focus of the device
    /// (wl_pointer, wl_touch, etc) used for the resize. It is up to the
    /// compositor to visually indicate that the resize is taking place,
    /// such as updating a pointer cursor, during the resize. There is no
    /// guarantee that the device focus will return when the resize is
    /// completed.
    ///
    /// The edges parameter specifies how the surface should be resized, and
    /// is one of the values of the resize_edge enum. Values not matching
    /// a variant of the enum will cause the invalid_resize_edge protocol error.
    /// The compositor may use this information to update the surface position
    /// for example when dragging the top left corner. The compositor may also
    /// use this information to adapt its behavior, e.g. choose an appropriate
    /// cursor image.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Resize {
        #[allow(clippy::doc_lazy_continuation)]
        /// The wl_seat of the user event.
        pub seat: ::cosplay_codec::ObjectId<cosplay_protocols_wayland::wl_seat::WlSeat>,
        #[allow(clippy::doc_lazy_continuation)]
        /// The serial of the user event.
        pub serial: u32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Which edge or corner is being dragged.
        pub edges: ::cosplay_codec::EnumArg<ResizeEdge, u32>,
    }
    impl ::cosplay_codec::Message for Resize {
        type Interface = XdgToplevel;
        const OP_CODE: u16 = 6u16;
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
    /// Set the maximum size.
    ///
    /// Set a maximum size for the window.
    ///
    /// The client can specify a maximum size so that the compositor does
    /// not try to configure the window beyond this size.
    ///
    /// The width and height arguments are in window geometry coordinates.
    /// See xdg_surface.set_window_geometry.
    ///
    /// Values set in this way are double-buffered, see wl_surface.commit.
    ///
    /// The compositor can use this information to allow or disallow
    /// different states like maximize or fullscreen and draw accurate
    /// animations.
    ///
    /// Similarly, a tiling window manager may use this information to
    /// place and resize client windows in a more effective way.
    ///
    /// The client should not rely on the compositor to obey the maximum
    /// size. The compositor may decide to ignore the values set by the
    /// client and request a larger size.
    ///
    /// If never set, or a value of zero in the request, means that the
    /// client has no expected maximum size in the given dimension.
    /// As a result, a client wishing to reset the maximum size
    /// to an unspecified state can use zero for width and height in the
    /// request.
    ///
    /// Requesting a maximum size to be smaller than the minimum size of
    /// a surface is illegal and will result in an invalid_size error.
    ///
    /// The width and height must be greater than or equal to zero. Using
    /// strictly negative values for width or height will result in an
    /// invalid_size error.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct SetMaxSize {
        #[allow(clippy::doc_lazy_continuation)]
        /// Maximum width of the window.
        pub width: i32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Maximum height of the window.
        pub height: i32,
    }
    impl ::cosplay_codec::Message for SetMaxSize {
        type Interface = XdgToplevel;
        const OP_CODE: u16 = 7u16;
        const NAME: &str = "set_max_size";
    }
    impl ::cosplay_codec::EncodeMessage for SetMaxSize {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.width, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.height, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for SetMaxSize {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                width: ::cosplay_codec::ParseArgument::parse(_bag)?,
                height: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Set the minimum size.
    ///
    /// Set a minimum size for the window.
    ///
    /// The client can specify a minimum size so that the compositor does
    /// not try to configure the window below this size.
    ///
    /// The width and height arguments are in window geometry coordinates.
    /// See xdg_surface.set_window_geometry.
    ///
    /// Values set in this way are double-buffered, see wl_surface.commit.
    ///
    /// The compositor can use this information to allow or disallow
    /// different states like maximize or fullscreen and draw accurate
    /// animations.
    ///
    /// Similarly, a tiling window manager may use this information to
    /// place and resize client windows in a more effective way.
    ///
    /// The client should not rely on the compositor to obey the minimum
    /// size. The compositor may decide to ignore the values set by the
    /// client and request a smaller size.
    ///
    /// If never set, or a value of zero in the request, means that the
    /// client has no expected minimum size in the given dimension.
    /// As a result, a client wishing to reset the minimum size
    /// to an unspecified state can use zero for width and height in the
    /// request.
    ///
    /// Requesting a minimum size to be larger than the maximum size of
    /// a surface is illegal and will result in an invalid_size error.
    ///
    /// The width and height must be greater than or equal to zero. Using
    /// strictly negative values for width and height will result in an
    /// invalid_size error.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct SetMinSize {
        #[allow(clippy::doc_lazy_continuation)]
        /// Minimum width of the window.
        pub width: i32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Minimum height of the window.
        pub height: i32,
    }
    impl ::cosplay_codec::Message for SetMinSize {
        type Interface = XdgToplevel;
        const OP_CODE: u16 = 8u16;
        const NAME: &str = "set_min_size";
    }
    impl ::cosplay_codec::EncodeMessage for SetMinSize {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.width, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.height, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for SetMinSize {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                width: ::cosplay_codec::ParseArgument::parse(_bag)?,
                height: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Maximize the window.
    ///
    /// Maximize the surface.
    ///
    /// After requesting that the surface should be maximized, the compositor
    /// will respond by emitting a configure event. Whether this configure
    /// actually sets the window maximized is subject to compositor policies.
    /// The client must then update its content, drawing in the configured
    /// state. The client must also acknowledge the configure when committing
    /// the new content (see ack_configure).
    ///
    /// It is up to the compositor to decide how and where to maximize the
    /// surface, for example which output and what region of the screen should
    /// be used.
    ///
    /// If the surface was already maximized, the compositor will still emit
    /// a configure event with the "maximized" state.
    ///
    /// If the surface is in a fullscreen state, this request has no direct
    /// effect. It may alter the state the surface is returned to when
    /// unmaximized unless overridden by the compositor.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct SetMaximized;
    impl ::cosplay_codec::Message for SetMaximized {
        type Interface = XdgToplevel;
        const OP_CODE: u16 = 9u16;
        const NAME: &str = "set_maximized";
    }
    impl ::cosplay_codec::EncodeMessage for SetMaximized {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {}
    }
    impl ::cosplay_codec::DecodeMessage for SetMaximized {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self)
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Unmaximize the window.
    ///
    /// Unmaximize the surface.
    ///
    /// After requesting that the surface should be unmaximized, the compositor
    /// will respond by emitting a configure event. Whether this actually
    /// un-maximizes the window is subject to compositor policies.
    /// If available and applicable, the compositor will include the window
    /// geometry dimensions the window had prior to being maximized in the
    /// configure event. The client must then update its content, drawing it in
    /// the configured state. The client must also acknowledge the configure
    /// when committing the new content (see ack_configure).
    ///
    /// It is up to the compositor to position the surface after it was
    /// unmaximized; usually the position the surface had before maximizing, if
    /// applicable.
    ///
    /// If the surface was already not maximized, the compositor will still
    /// emit a configure event without the "maximized" state.
    ///
    /// If the surface is in a fullscreen state, this request has no direct
    /// effect. It may alter the state the surface is returned to when
    /// unmaximized unless overridden by the compositor.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct UnsetMaximized;
    impl ::cosplay_codec::Message for UnsetMaximized {
        type Interface = XdgToplevel;
        const OP_CODE: u16 = 10u16;
        const NAME: &str = "unset_maximized";
    }
    impl ::cosplay_codec::EncodeMessage for UnsetMaximized {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {}
    }
    impl ::cosplay_codec::DecodeMessage for UnsetMaximized {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self)
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Set the window as fullscreen on an output.
    ///
    /// Make the surface fullscreen.
    ///
    /// After requesting that the surface should be fullscreened, the
    /// compositor will respond by emitting a configure event. Whether the
    /// client is actually put into a fullscreen state is subject to compositor
    /// policies. The client must also acknowledge the configure when
    /// committing the new content (see ack_configure).
    ///
    /// The output passed by the request indicates the client's preference as
    /// to which display it should be set fullscreen on. If this value is NULL,
    /// it's up to the compositor to choose which display will be used to map
    /// this surface.
    ///
    /// If the surface doesn't cover the whole output, the compositor will
    /// position the surface in the center of the output and compensate with
    /// border fill covering the rest of the output. The content of the
    /// border fill is undefined, but should be assumed to be in some way that
    /// attempts to blend into the surrounding area (e.g. solid black).
    ///
    /// If the fullscreened surface is not opaque, the compositor must make
    /// sure that other screen content not part of the same surface tree (made
    /// up of subsurfaces, popups or similarly coupled surfaces) are not
    /// visible below the fullscreened surface.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct SetFullscreen {
        #[allow(clippy::doc_lazy_continuation)]
        /// Preferred output to place surface on.
        pub output: ::std::option::Option<
            ::cosplay_codec::ObjectId<cosplay_protocols_wayland::wl_output::WlOutput>,
        >,
    }
    impl ::cosplay_codec::Message for SetFullscreen {
        type Interface = XdgToplevel;
        const OP_CODE: u16 = 11u16;
        const NAME: &str = "set_fullscreen";
    }
    impl ::cosplay_codec::EncodeMessage for SetFullscreen {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.output, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for SetFullscreen {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                output: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Unset the window as fullscreen.
    ///
    /// Make the surface no longer fullscreen.
    ///
    /// After requesting that the surface should be unfullscreened, the
    /// compositor will respond by emitting a configure event.
    /// Whether this actually removes the fullscreen state of the client is
    /// subject to compositor policies.
    ///
    /// Making a surface unfullscreen sets states for the surface based on the following:
    /// * the state(s) it may have had before becoming fullscreen
    /// * any state(s) decided by the compositor
    /// * any state(s) requested by the client while the surface was fullscreen
    ///
    /// The compositor may include the previous window geometry dimensions in
    /// the configure event, if applicable.
    ///
    /// The client must also acknowledge the configure when committing the new
    /// content (see ack_configure).
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct UnsetFullscreen;
    impl ::cosplay_codec::Message for UnsetFullscreen {
        type Interface = XdgToplevel;
        const OP_CODE: u16 = 12u16;
        const NAME: &str = "unset_fullscreen";
    }
    impl ::cosplay_codec::EncodeMessage for UnsetFullscreen {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {}
    }
    impl ::cosplay_codec::DecodeMessage for UnsetFullscreen {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self)
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Set the window as minimized.
    ///
    /// Request that the compositor minimize your surface. There is no
    /// way to know if the surface is currently minimized, nor is there
    /// any way to unset minimization on this surface.
    ///
    /// If you are looking to throttle redrawing when minimized, please
    /// instead use the wl_surface.frame event for this, as this will
    /// also work with live previews on windows in Alt-Tab, Expose or
    /// similar compositor features.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct SetMinimized;
    impl ::cosplay_codec::Message for SetMinimized {
        type Interface = XdgToplevel;
        const OP_CODE: u16 = 13u16;
        const NAME: &str = "set_minimized";
    }
    impl ::cosplay_codec::EncodeMessage for SetMinimized {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {}
    }
    impl ::cosplay_codec::DecodeMessage for SetMinimized {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self)
        }
    }
    #[derive(Debug)]
    pub enum XdgToplevelRequest {
        Destroy(Destroy),
        SetParent(SetParent),
        SetTitle(SetTitle),
        SetAppId(SetAppId),
        ShowWindowMenu(ShowWindowMenu),
        Move(Move),
        Resize(Resize),
        SetMaxSize(SetMaxSize),
        SetMinSize(SetMinSize),
        SetMaximized(SetMaximized),
        UnsetMaximized(UnsetMaximized),
        SetFullscreen(SetFullscreen),
        UnsetFullscreen(UnsetFullscreen),
        SetMinimized(SetMinimized),
    }
    impl ::cosplay_codec::Inbound<::cosplay_codec::Request> for XdgToplevel {
        type Enum = XdgToplevelRequest;
        fn from_opaque(
            message: ::cosplay_codec::OpaqueMessage,
        ) -> Result<Self::Enum, ::cosplay_codec::IntoInboundError> {
            #[allow(clippy::match_single_binding)]
            match message.opcode() {
                <Destroy as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(XdgToplevelRequest::Destroy)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<Destroy>,
                        )
                }
                <SetParent as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(XdgToplevelRequest::SetParent)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<SetParent>,
                        )
                }
                <SetTitle as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(XdgToplevelRequest::SetTitle)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<SetTitle>,
                        )
                }
                <SetAppId as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(XdgToplevelRequest::SetAppId)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<SetAppId>,
                        )
                }
                <ShowWindowMenu as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(XdgToplevelRequest::ShowWindowMenu)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<
                                ShowWindowMenu,
                            >,
                        )
                }
                <Move as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(XdgToplevelRequest::Move)
                        .map_err(::cosplay_codec::IntoInboundError::from_decode::<Move>)
                }
                <Resize as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(XdgToplevelRequest::Resize)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<Resize>,
                        )
                }
                <SetMaxSize as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(XdgToplevelRequest::SetMaxSize)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<SetMaxSize>,
                        )
                }
                <SetMinSize as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(XdgToplevelRequest::SetMinSize)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<SetMinSize>,
                        )
                }
                <SetMaximized as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(XdgToplevelRequest::SetMaximized)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<
                                SetMaximized,
                            >,
                        )
                }
                <UnsetMaximized as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(XdgToplevelRequest::UnsetMaximized)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<
                                UnsetMaximized,
                            >,
                        )
                }
                <SetFullscreen as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(XdgToplevelRequest::SetFullscreen)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<
                                SetFullscreen,
                            >,
                        )
                }
                <UnsetFullscreen as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(XdgToplevelRequest::UnsetFullscreen)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<
                                UnsetFullscreen,
                            >,
                        )
                }
                <SetMinimized as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(XdgToplevelRequest::SetMinimized)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<
                                SetMinimized,
                            >,
                        )
                }
                _ => Err(::cosplay_codec::IntoInboundError::UnknownOpcode(message)),
            }
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Suggest a surface change.
    ///
    /// This configure event asks the client to resize its toplevel surface or
    /// to change its state. The configured state should not be applied
    /// immediately. See xdg_surface.configure for details.
    ///
    /// The width and height arguments specify a hint to the window
    /// about how its surface should be resized in window geometry
    /// coordinates. See set_window_geometry.
    ///
    /// If the width or height arguments are zero, it means the client
    /// should decide its own window dimension. This may happen when the
    /// compositor needs to configure the state of the surface but doesn't
    /// have any information about any previous or expected dimension.
    ///
    /// The width and height must be greater than or equal to zero.
    ///
    /// The states listed in the event specify how the width/height
    /// arguments should be interpreted, and possibly how it should be
    /// drawn.
    ///
    /// The states are sent as an array of 32-bit unsigned integers in
    /// native endianness. State values are defined in the state enum.
    ///
    /// Clients must send an ack_configure in response to this event. See
    /// xdg_surface.configure and xdg_surface.ack_configure for details.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Configure {
        #[allow(clippy::doc_lazy_continuation)]
        /// Suggested width of window.
        pub width: i32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Suggested height of window.
        pub height: i32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Suggested states of the window.
        pub states: ::std::vec::Vec<u8>,
    }
    impl ::cosplay_codec::Message for Configure {
        type Interface = XdgToplevel;
        const OP_CODE: u16 = 0u16;
        const NAME: &str = "configure";
    }
    impl ::cosplay_codec::EncodeMessage for Configure {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.width, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.height, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.states, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for Configure {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                width: ::cosplay_codec::ParseArgument::parse(_bag)?,
                height: ::cosplay_codec::ParseArgument::parse(_bag)?,
                states: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Surface wants to be closed.
    ///
    /// The close event is sent by the compositor when the user
    /// wants the surface to be closed. This should be equivalent to
    /// the user clicking the close button in client-side decorations,
    /// if your application has any.
    ///
    /// This is only a request that the user intends to close the
    /// window. The client may choose to ignore this request, or show
    /// a dialog to ask the user to save their data, etc.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Close;
    impl ::cosplay_codec::Message for Close {
        type Interface = XdgToplevel;
        const OP_CODE: u16 = 1u16;
        const NAME: &str = "close";
    }
    impl ::cosplay_codec::EncodeMessage for Close {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {}
    }
    impl ::cosplay_codec::DecodeMessage for Close {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self)
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Recommended window geometry bounds.
    ///
    /// The configure_bounds event may be sent prior to a xdg_toplevel.configure
    /// event to communicate the bounds a window geometry size is recommended
    /// to constrain to.
    ///
    /// The passed width and height are in surface coordinate space. If width
    /// and height are 0, it means bounds is unknown and equivalent to as if no
    /// configure_bounds event was ever sent for this surface.
    ///
    /// The bounds can for example correspond to the size of a monitor excluding
    /// any panels or other shell components, so that a surface isn't created in
    /// a way that it cannot fit.
    ///
    /// The bounds may change at any point, and in such a case, a new
    /// xdg_toplevel.configure_bounds will be sent, followed by
    /// xdg_toplevel.configure and xdg_surface.configure.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct ConfigureBounds {
        #[allow(clippy::doc_lazy_continuation)]
        /// Suggested maximum width of surface.
        pub width: i32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Suggested maximum height of surface.
        pub height: i32,
    }
    impl ::cosplay_codec::Message for ConfigureBounds {
        type Interface = XdgToplevel;
        const OP_CODE: u16 = 2u16;
        const NAME: &str = "configure_bounds";
    }
    impl ::cosplay_codec::EncodeMessage for ConfigureBounds {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.width, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.height, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for ConfigureBounds {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                width: ::cosplay_codec::ParseArgument::parse(_bag)?,
                height: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Compositor capabilities.
    ///
    /// This event advertises the capabilities supported by the compositor. If
    /// a capability isn't supported, clients should hide or disable the UI
    /// elements that expose this functionality. For instance, if the
    /// compositor doesn't advertise support for minimized toplevels, a button
    /// triggering the set_minimized request should not be displayed.
    ///
    /// The compositor will ignore requests it doesn't support. For instance,
    /// a compositor which doesn't advertise support for minimized will ignore
    /// set_minimized requests.
    ///
    /// Compositors must send this event once before the first
    /// xdg_surface.configure event. When the capabilities change, compositors
    /// must send this event again and then send an xdg_surface.configure
    /// event.
    ///
    /// The configured state should not be applied immediately. See
    /// xdg_surface.configure for details.
    ///
    /// The capabilities are sent as an array of 32-bit unsigned integers in
    /// native endianness. Capability values are defined in the wm_capabilities enum.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct WmCapabilities {
        #[allow(clippy::doc_lazy_continuation)]
        /// Array of 32-bit capabilities.
        pub capabilities: ::std::vec::Vec<u8>,
    }
    impl ::cosplay_codec::Message for WmCapabilities {
        type Interface = XdgToplevel;
        const OP_CODE: u16 = 3u16;
        const NAME: &str = "wm_capabilities";
    }
    impl ::cosplay_codec::EncodeMessage for WmCapabilities {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.capabilities, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for WmCapabilities {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                capabilities: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[derive(Debug)]
    pub enum XdgToplevelEvent {
        Configure(Configure),
        Close(Close),
        ConfigureBounds(ConfigureBounds),
        WmCapabilities(WmCapabilities),
    }
    impl ::cosplay_codec::Inbound<::cosplay_codec::Event> for XdgToplevel {
        type Enum = XdgToplevelEvent;
        fn from_opaque(
            message: ::cosplay_codec::OpaqueMessage,
        ) -> Result<Self::Enum, ::cosplay_codec::IntoInboundError> {
            #[allow(clippy::match_single_binding)]
            match message.opcode() {
                <Configure as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(XdgToplevelEvent::Configure)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<Configure>,
                        )
                }
                <Close as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(XdgToplevelEvent::Close)
                        .map_err(::cosplay_codec::IntoInboundError::from_decode::<Close>)
                }
                <ConfigureBounds as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(XdgToplevelEvent::ConfigureBounds)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<
                                ConfigureBounds,
                            >,
                        )
                }
                <WmCapabilities as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(XdgToplevelEvent::WmCapabilities)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<
                                WmCapabilities,
                            >,
                        )
                }
                _ => Err(::cosplay_codec::IntoInboundError::UnknownOpcode(message)),
            }
        }
    }
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum Error {
        #[allow(clippy::doc_lazy_continuation)]
        /// Provided value is         not a valid variant of the resize_edge enum.
        InvalidResizeEdge,
        #[allow(clippy::doc_lazy_continuation)]
        /// Invalid parent toplevel.
        InvalidParent,
        #[allow(clippy::doc_lazy_continuation)]
        /// Client provided an invalid min or max size.
        InvalidSize,
        /// Fallback variant for undocumented entry values.
        ///
        /// Stored as an i64 to accommodate for both i32 and u32 reprs.
        Other(i64),
    }
    impl ::cosplay_codec::Enumeration<u32> for Error {
        fn from_repr(repr: u32) -> Self {
            #[allow(clippy::match_single_binding)]
            match repr {
                0 => Error::InvalidResizeEdge,
                1 => Error::InvalidParent,
                2 => Error::InvalidSize,
                other => Error::Other(other as i64),
            }
        }
        fn to_repr(&self) -> u32 {
            match self {
                Error::InvalidResizeEdge => 0,
                Error::InvalidParent => 1,
                Error::InvalidSize => 2,
                Error::Other(other) => *other as u32,
            }
        }
    }
    impl ::cosplay_codec::Enumeration<i32> for Error {
        fn from_repr(repr: i32) -> Self {
            #[allow(clippy::match_single_binding)]
            match repr {
                0 => Error::InvalidResizeEdge,
                1 => Error::InvalidParent,
                2 => Error::InvalidSize,
                other => Error::Other(other as i64),
            }
        }
        fn to_repr(&self) -> i32 {
            match self {
                Error::InvalidResizeEdge => 0,
                Error::InvalidParent => 1,
                Error::InvalidSize => 2,
                Error::Other(other) => *other as i32,
            }
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Edge values for resizing.
    ///
    /// These values are used to indicate which edge of a surface
    /// is being dragged in a resize operation.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum ResizeEdge {
        #[allow(clippy::doc_lazy_continuation)]
        None,
        #[allow(clippy::doc_lazy_continuation)]
        Top,
        #[allow(clippy::doc_lazy_continuation)]
        Bottom,
        #[allow(clippy::doc_lazy_continuation)]
        Left,
        #[allow(clippy::doc_lazy_continuation)]
        TopLeft,
        #[allow(clippy::doc_lazy_continuation)]
        BottomLeft,
        #[allow(clippy::doc_lazy_continuation)]
        Right,
        #[allow(clippy::doc_lazy_continuation)]
        TopRight,
        #[allow(clippy::doc_lazy_continuation)]
        BottomRight,
        /// Fallback variant for undocumented entry values.
        ///
        /// Stored as an i64 to accommodate for both i32 and u32 reprs.
        Other(i64),
    }
    impl ::cosplay_codec::Enumeration<u32> for ResizeEdge {
        fn from_repr(repr: u32) -> Self {
            #[allow(clippy::match_single_binding)]
            match repr {
                0 => ResizeEdge::None,
                1 => ResizeEdge::Top,
                2 => ResizeEdge::Bottom,
                4 => ResizeEdge::Left,
                5 => ResizeEdge::TopLeft,
                6 => ResizeEdge::BottomLeft,
                8 => ResizeEdge::Right,
                9 => ResizeEdge::TopRight,
                10 => ResizeEdge::BottomRight,
                other => ResizeEdge::Other(other as i64),
            }
        }
        fn to_repr(&self) -> u32 {
            match self {
                ResizeEdge::None => 0,
                ResizeEdge::Top => 1,
                ResizeEdge::Bottom => 2,
                ResizeEdge::Left => 4,
                ResizeEdge::TopLeft => 5,
                ResizeEdge::BottomLeft => 6,
                ResizeEdge::Right => 8,
                ResizeEdge::TopRight => 9,
                ResizeEdge::BottomRight => 10,
                ResizeEdge::Other(other) => *other as u32,
            }
        }
    }
    impl ::cosplay_codec::Enumeration<i32> for ResizeEdge {
        fn from_repr(repr: i32) -> Self {
            #[allow(clippy::match_single_binding)]
            match repr {
                0 => ResizeEdge::None,
                1 => ResizeEdge::Top,
                2 => ResizeEdge::Bottom,
                4 => ResizeEdge::Left,
                5 => ResizeEdge::TopLeft,
                6 => ResizeEdge::BottomLeft,
                8 => ResizeEdge::Right,
                9 => ResizeEdge::TopRight,
                10 => ResizeEdge::BottomRight,
                other => ResizeEdge::Other(other as i64),
            }
        }
        fn to_repr(&self) -> i32 {
            match self {
                ResizeEdge::None => 0,
                ResizeEdge::Top => 1,
                ResizeEdge::Bottom => 2,
                ResizeEdge::Left => 4,
                ResizeEdge::TopLeft => 5,
                ResizeEdge::BottomLeft => 6,
                ResizeEdge::Right => 8,
                ResizeEdge::TopRight => 9,
                ResizeEdge::BottomRight => 10,
                ResizeEdge::Other(other) => *other as i32,
            }
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Types of state on the surface.
    ///
    /// The different state values used on the surface. This is designed for
    /// state values like maximized, fullscreen. It is paired with the
    /// configure event to ensure that both the client and the compositor
    /// setting the state can be synchronized.
    ///
    /// States set in this way are double-buffered, see wl_surface.commit.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum State {
        #[allow(clippy::doc_lazy_continuation)]
        /// The surface is maximized the surface is maximized.
        ///
        /// The surface is maximized. The window geometry specified in the configure
        /// event must be obeyed by the client, or the xdg_wm_base.invalid_surface_state
        /// error is raised.
        ///
        /// The client should draw without shadow or other
        /// decoration outside of the window geometry.
        Maximized,
        #[allow(clippy::doc_lazy_continuation)]
        /// The surface is fullscreen the surface is fullscreen.
        ///
        /// The surface is fullscreen. The window geometry specified in the
        /// configure event is a maximum; the client cannot resize beyond it. For
        /// a surface to cover the whole fullscreened area, the geometry
        /// dimensions must be obeyed by the client. For more details, see
        /// xdg_toplevel.set_fullscreen.
        Fullscreen,
        #[allow(clippy::doc_lazy_continuation)]
        /// The surface is being resized the surface is being resized.
        ///
        /// The surface is being resized. The window geometry specified in the
        /// configure event is a maximum; the client cannot resize beyond it.
        /// Clients that have aspect ratio or cell sizing configuration can use
        /// a smaller size, however.
        Resizing,
        #[allow(clippy::doc_lazy_continuation)]
        /// The surface is now activated the surface is now activated.
        ///
        /// Client window decorations should be painted as if the window is
        /// active. Do not assume this means that the window actually has
        /// keyboard or pointer focus.
        Activated,
        #[allow(clippy::doc_lazy_continuation)]
        /// The surface’s left edge is tiled.
        ///
        /// The window is currently in a tiled layout and the left edge is
        /// considered to be adjacent to another part of the tiling grid.
        ///
        /// The client should draw without shadow or other decoration outside of
        /// the window geometry on the left edge.
        TiledLeft,
        #[allow(clippy::doc_lazy_continuation)]
        /// The surface’s right edge is tiled.
        ///
        /// The window is currently in a tiled layout and the right edge is
        /// considered to be adjacent to another part of the tiling grid.
        ///
        /// The client should draw without shadow or other decoration outside of
        /// the window geometry on the right edge.
        TiledRight,
        #[allow(clippy::doc_lazy_continuation)]
        /// The surface’s top edge is tiled.
        ///
        /// The window is currently in a tiled layout and the top edge is
        /// considered to be adjacent to another part of the tiling grid.
        ///
        /// The client should draw without shadow or other decoration outside of
        /// the window geometry on the top edge.
        TiledTop,
        #[allow(clippy::doc_lazy_continuation)]
        /// The surface’s bottom edge is tiled.
        ///
        /// The window is currently in a tiled layout and the bottom edge is
        /// considered to be adjacent to another part of the tiling grid.
        ///
        /// The client should draw without shadow or other decoration outside of
        /// the window geometry on the bottom edge.
        TiledBottom,
        #[allow(clippy::doc_lazy_continuation)]
        /// Surface repaint is suspended.
        ///
        /// The surface is currently not ordinarily being repainted; for
        /// example because its content is occluded by another window, or its
        /// outputs are switched off due to screen locking.
        Suspended,
        #[allow(clippy::doc_lazy_continuation)]
        /// The surface’s left edge is constrained.
        ///
        /// The left edge of the window is currently constrained, meaning it
        /// shouldn't attempt to resize from that edge. It can for example mean
        /// it's tiled next to a monitor edge on the constrained side of the
        /// window.
        ConstrainedLeft,
        #[allow(clippy::doc_lazy_continuation)]
        /// The surface’s right edge is constrained.
        ///
        /// The right edge of the window is currently constrained, meaning it
        /// shouldn't attempt to resize from that edge. It can for example mean
        /// it's tiled next to a monitor edge on the constrained side of the
        /// window.
        ConstrainedRight,
        #[allow(clippy::doc_lazy_continuation)]
        /// The surface’s top edge is constrained.
        ///
        /// The top edge of the window is currently constrained, meaning it
        /// shouldn't attempt to resize from that edge. It can for example mean
        /// it's tiled next to a monitor edge on the constrained side of the
        /// window.
        ConstrainedTop,
        #[allow(clippy::doc_lazy_continuation)]
        /// The surface’s bottom edge is constrained.
        ///
        /// The bottom edge of the window is currently constrained, meaning it
        /// shouldn't attempt to resize from that edge. It can for example mean
        /// it's tiled next to a monitor edge on the constrained side of the
        /// window.
        ConstrainedBottom,
        /// Fallback variant for undocumented entry values.
        ///
        /// Stored as an i64 to accommodate for both i32 and u32 reprs.
        Other(i64),
    }
    impl ::cosplay_codec::Enumeration<u32> for State {
        fn from_repr(repr: u32) -> Self {
            #[allow(clippy::match_single_binding)]
            match repr {
                1 => State::Maximized,
                2 => State::Fullscreen,
                3 => State::Resizing,
                4 => State::Activated,
                5 => State::TiledLeft,
                6 => State::TiledRight,
                7 => State::TiledTop,
                8 => State::TiledBottom,
                9 => State::Suspended,
                10 => State::ConstrainedLeft,
                11 => State::ConstrainedRight,
                12 => State::ConstrainedTop,
                13 => State::ConstrainedBottom,
                other => State::Other(other as i64),
            }
        }
        fn to_repr(&self) -> u32 {
            match self {
                State::Maximized => 1,
                State::Fullscreen => 2,
                State::Resizing => 3,
                State::Activated => 4,
                State::TiledLeft => 5,
                State::TiledRight => 6,
                State::TiledTop => 7,
                State::TiledBottom => 8,
                State::Suspended => 9,
                State::ConstrainedLeft => 10,
                State::ConstrainedRight => 11,
                State::ConstrainedTop => 12,
                State::ConstrainedBottom => 13,
                State::Other(other) => *other as u32,
            }
        }
    }
    impl ::cosplay_codec::Enumeration<i32> for State {
        fn from_repr(repr: i32) -> Self {
            #[allow(clippy::match_single_binding)]
            match repr {
                1 => State::Maximized,
                2 => State::Fullscreen,
                3 => State::Resizing,
                4 => State::Activated,
                5 => State::TiledLeft,
                6 => State::TiledRight,
                7 => State::TiledTop,
                8 => State::TiledBottom,
                9 => State::Suspended,
                10 => State::ConstrainedLeft,
                11 => State::ConstrainedRight,
                12 => State::ConstrainedTop,
                13 => State::ConstrainedBottom,
                other => State::Other(other as i64),
            }
        }
        fn to_repr(&self) -> i32 {
            match self {
                State::Maximized => 1,
                State::Fullscreen => 2,
                State::Resizing => 3,
                State::Activated => 4,
                State::TiledLeft => 5,
                State::TiledRight => 6,
                State::TiledTop => 7,
                State::TiledBottom => 8,
                State::Suspended => 9,
                State::ConstrainedLeft => 10,
                State::ConstrainedRight => 11,
                State::ConstrainedTop => 12,
                State::ConstrainedBottom => 13,
                State::Other(other) => *other as i32,
            }
        }
    }
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum WmCapability {
        #[allow(clippy::doc_lazy_continuation)]
        /// Show_window_menu is available.
        WindowMenu,
        #[allow(clippy::doc_lazy_continuation)]
        /// Set_maximized and unset_maximized are available.
        Maximize,
        #[allow(clippy::doc_lazy_continuation)]
        /// Set_fullscreen and unset_fullscreen are available.
        Fullscreen,
        #[allow(clippy::doc_lazy_continuation)]
        /// Set_minimized is available.
        Minimize,
        /// Fallback variant for undocumented entry values.
        ///
        /// Stored as an i64 to accommodate for both i32 and u32 reprs.
        Other(i64),
    }
    impl ::cosplay_codec::Enumeration<u32> for WmCapability {
        fn from_repr(repr: u32) -> Self {
            #[allow(clippy::match_single_binding)]
            match repr {
                1 => WmCapability::WindowMenu,
                2 => WmCapability::Maximize,
                3 => WmCapability::Fullscreen,
                4 => WmCapability::Minimize,
                other => WmCapability::Other(other as i64),
            }
        }
        fn to_repr(&self) -> u32 {
            match self {
                WmCapability::WindowMenu => 1,
                WmCapability::Maximize => 2,
                WmCapability::Fullscreen => 3,
                WmCapability::Minimize => 4,
                WmCapability::Other(other) => *other as u32,
            }
        }
    }
    impl ::cosplay_codec::Enumeration<i32> for WmCapability {
        fn from_repr(repr: i32) -> Self {
            #[allow(clippy::match_single_binding)]
            match repr {
                1 => WmCapability::WindowMenu,
                2 => WmCapability::Maximize,
                3 => WmCapability::Fullscreen,
                4 => WmCapability::Minimize,
                other => WmCapability::Other(other as i64),
            }
        }
        fn to_repr(&self) -> i32 {
            match self {
                WmCapability::WindowMenu => 1,
                WmCapability::Maximize => 2,
                WmCapability::Fullscreen => 3,
                WmCapability::Minimize => 4,
                WmCapability::Other(other) => *other as i32,
            }
        }
    }
}
pub mod xdg_popup {
    #[allow(clippy::doc_lazy_continuation)]
    /// Short-lived, popup surfaces for menus.
    ///
    /// A popup surface is a short-lived, temporary surface. It can be used to
    /// implement for example menus, popovers, tooltips and other similar user
    /// interface concepts.
    ///
    /// A popup can be made to take an explicit grab. See xdg_popup.grab for
    /// details.
    ///
    /// When the popup is dismissed, a popup_done event will be sent out, and at
    /// the same time the surface will be unmapped. See the xdg_popup.popup_done
    /// event for details.
    ///
    /// Explicitly destroying the xdg_popup object will also dismiss the popup and
    /// unmap the surface. Clients that want to dismiss the popup when another
    /// surface of their own is clicked should dismiss the popup using the destroy
    /// request.
    ///
    /// A newly created xdg_popup will be stacked on top of all previously created
    /// xdg_popup surfaces associated with the same xdg_toplevel.
    ///
    /// The parent of an xdg_popup must be mapped (see the xdg_surface
    /// description) before the xdg_popup itself.
    ///
    /// The client must call wl_surface.commit on the corresponding wl_surface
    /// for the xdg_popup state to take effect.
    pub struct XdgPopup;
    impl ::cosplay_codec::Interface for XdgPopup {
        const NAME: &str = "xdg_popup";
        const VERSION: u32 = 7u32;
        const FROZEN: bool = false;
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Remove xdg_popup interface.
    ///
    /// This destroys the popup. Explicitly destroying the xdg_popup
    /// object will also dismiss the popup, and unmap the surface.
    ///
    /// If this xdg_popup is not the "topmost" popup, the
    /// xdg_wm_base.not_the_topmost_popup protocol error will be sent.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Destroy;
    impl ::cosplay_codec::Message for Destroy {
        type Interface = XdgPopup;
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
    impl ::cosplay_codec::ReleaseRequest for XdgPopup {
        type Message = Destroy;
        fn message() -> Self::Message {
            Destroy
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Make the popup take an explicit grab.
    ///
    /// This request makes the created popup take an explicit grab. An explicit
    /// grab will be dismissed when the user dismisses the popup, or when the
    /// client destroys the xdg_popup. This can be done by the user clicking
    /// outside the surface, using the keyboard, or even locking the screen
    /// through closing the lid or a timeout.
    ///
    /// If the compositor denies the grab, the popup will be immediately
    /// dismissed.
    ///
    /// This request must be used in response to some sort of user action like a
    /// button press, key press, or touch down event. The serial number of the
    /// event should be passed as 'serial'.
    ///
    /// The parent of a grabbing popup must either be an xdg_toplevel surface or
    /// another xdg_popup with an explicit grab. If the parent is another
    /// xdg_popup it means that the popups are nested, with this popup now being
    /// the topmost popup.
    ///
    /// Nested popups must be destroyed in the reverse order they were created
    /// in, e.g. the only popup you are allowed to destroy at all times is the
    /// topmost one.
    ///
    /// When compositors choose to dismiss a popup, they may dismiss every
    /// nested grabbing popup as well. When a compositor dismisses popups, it
    /// will follow the same dismissing order as required from the client.
    ///
    /// If the topmost grabbing popup is destroyed, the grab will be returned to
    /// the parent of the popup, if that parent previously had an explicit grab.
    ///
    /// If the parent is a grabbing popup which has already been dismissed, this
    /// popup will be immediately dismissed. If the parent is a popup that did
    /// not take an explicit grab, an error will be raised.
    ///
    /// During a popup grab, the client owning the grab will receive pointer
    /// and touch events for all their surfaces as normal (similar to an
    /// "owner-events" grab in X11 parlance), while the top most grabbing popup
    /// will always have keyboard focus.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Grab {
        #[allow(clippy::doc_lazy_continuation)]
        /// The wl_seat of the user event.
        pub seat: ::cosplay_codec::ObjectId<cosplay_protocols_wayland::wl_seat::WlSeat>,
        #[allow(clippy::doc_lazy_continuation)]
        /// The serial of the user event.
        pub serial: u32,
    }
    impl ::cosplay_codec::Message for Grab {
        type Interface = XdgPopup;
        const OP_CODE: u16 = 1u16;
        const NAME: &str = "grab";
    }
    impl ::cosplay_codec::EncodeMessage for Grab {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.seat, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.serial, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for Grab {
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
    /// Recalculate the popup's location.
    ///
    /// Reposition an already-mapped popup. The popup will be placed given the
    /// details in the passed xdg_positioner object, and a
    /// xdg_popup.repositioned followed by xdg_popup.configure and
    /// xdg_surface.configure will be emitted in response. Any parameters set
    /// by the previous positioner will be discarded.
    ///
    /// The passed token will be sent in the corresponding
    /// xdg_popup.repositioned event. The new popup position will not take
    /// effect until the corresponding configure event is acknowledged by the
    /// client. See xdg_popup.repositioned for details. The token itself is
    /// opaque, and has no other special meaning.
    ///
    /// If multiple reposition requests are sent, the compositor may skip all
    /// but the last one.
    ///
    /// If the popup is repositioned in response to a configure event for its
    /// parent, the client should send an xdg_positioner.set_parent_configure
    /// and possibly an xdg_positioner.set_parent_size request to allow the
    /// compositor to properly constrain the popup.
    ///
    /// If the popup is repositioned together with a parent that is being
    /// resized, but not in response to a configure event, the client should
    /// send an xdg_positioner.set_parent_size request.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Reposition {
        #[allow(clippy::doc_lazy_continuation)]
        pub positioner: ::cosplay_codec::ObjectId<crate::xdg_positioner::XdgPositioner>,
        #[allow(clippy::doc_lazy_continuation)]
        /// Reposition request token.
        pub token: u32,
    }
    impl ::cosplay_codec::Message for Reposition {
        type Interface = XdgPopup;
        const OP_CODE: u16 = 2u16;
        const NAME: &str = "reposition";
    }
    impl ::cosplay_codec::EncodeMessage for Reposition {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.positioner, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.token, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for Reposition {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                positioner: ::cosplay_codec::ParseArgument::parse(_bag)?,
                token: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[derive(Debug)]
    pub enum XdgPopupRequest {
        Destroy(Destroy),
        Grab(Grab),
        Reposition(Reposition),
    }
    impl ::cosplay_codec::Inbound<::cosplay_codec::Request> for XdgPopup {
        type Enum = XdgPopupRequest;
        fn from_opaque(
            message: ::cosplay_codec::OpaqueMessage,
        ) -> Result<Self::Enum, ::cosplay_codec::IntoInboundError> {
            #[allow(clippy::match_single_binding)]
            match message.opcode() {
                <Destroy as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(XdgPopupRequest::Destroy)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<Destroy>,
                        )
                }
                <Grab as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(XdgPopupRequest::Grab)
                        .map_err(::cosplay_codec::IntoInboundError::from_decode::<Grab>)
                }
                <Reposition as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(XdgPopupRequest::Reposition)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<Reposition>,
                        )
                }
                _ => Err(::cosplay_codec::IntoInboundError::UnknownOpcode(message)),
            }
        }
    }
    #[allow(clippy::doc_lazy_continuation)]
    /// Configure the popup surface.
    ///
    /// This event asks the popup surface to configure itself given the
    /// configuration. The configured state should not be applied immediately.
    /// See xdg_surface.configure for details.
    ///
    /// The x and y arguments represent the position the popup was placed at
    /// given the xdg_positioner rule, relative to the upper left corner of the
    /// window geometry of the parent surface.
    ///
    /// For version 2 or older, the configure event for an xdg_popup is only
    /// ever sent once for the initial configuration. Starting with version 3,
    /// it may be sent again if the popup is setup with an xdg_positioner with
    /// set_reactive requested, or in response to xdg_popup.reposition requests.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Configure {
        #[allow(clippy::doc_lazy_continuation)]
        /// X position relative to parent surface window geometry.
        pub x: i32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Y position relative to parent surface window geometry.
        pub y: i32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Window geometry width.
        pub width: i32,
        #[allow(clippy::doc_lazy_continuation)]
        /// Window geometry height.
        pub height: i32,
    }
    impl ::cosplay_codec::Message for Configure {
        type Interface = XdgPopup;
        const OP_CODE: u16 = 0u16;
        const NAME: &str = "configure";
    }
    impl ::cosplay_codec::EncodeMessage for Configure {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.x, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.y, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.width, _bag);
            ::cosplay_codec::MarshalArgument::marshal(self.height, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for Configure {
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
    /// Popup interaction is done.
    ///
    /// The popup_done event is sent out when a popup is dismissed by the
    /// compositor. The client should destroy the xdg_popup object at this
    /// point.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct PopupDone;
    impl ::cosplay_codec::Message for PopupDone {
        type Interface = XdgPopup;
        const OP_CODE: u16 = 1u16;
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
    #[allow(clippy::doc_lazy_continuation)]
    /// Signal the completion of a repositioned request.
    ///
    /// The repositioned event is sent as part of a popup configuration
    /// sequence, together with xdg_popup.configure and lastly
    /// xdg_surface.configure to notify the completion of a reposition request.
    ///
    /// The repositioned event is to notify about the completion of a
    /// xdg_popup.reposition request. The token argument is the token passed
    /// in the xdg_popup.reposition request.
    ///
    /// Immediately after this event is emitted, xdg_popup.configure and
    /// xdg_surface.configure will be sent with the updated size and position,
    /// as well as a new configure serial.
    ///
    /// The client should optionally update the content of the popup, but must
    /// acknowledge the new popup configuration for the new position to take
    /// effect. See xdg_surface.ack_configure for details.
    #[derive(Debug)]
    #[derive(Clone, PartialEq)]
    pub struct Repositioned {
        #[allow(clippy::doc_lazy_continuation)]
        /// Reposition request token.
        pub token: u32,
    }
    impl ::cosplay_codec::Message for Repositioned {
        type Interface = XdgPopup;
        const OP_CODE: u16 = 2u16;
        const NAME: &str = "repositioned";
    }
    impl ::cosplay_codec::EncodeMessage for Repositioned {
        fn encode(self, _bag: &mut ::cosplay_codec::ArgumentBag) {
            ::cosplay_codec::MarshalArgument::marshal(self.token, _bag);
        }
    }
    impl ::cosplay_codec::DecodeMessage for Repositioned {
        fn decode(
            _bag: &mut ::cosplay_codec::ArgumentBag,
        ) -> Result<Self, ::cosplay_codec::ArgumentDecodeError> {
            Ok(Self {
                token: ::cosplay_codec::ParseArgument::parse(_bag)?,
            })
        }
    }
    #[derive(Debug)]
    pub enum XdgPopupEvent {
        Configure(Configure),
        PopupDone(PopupDone),
        Repositioned(Repositioned),
    }
    impl ::cosplay_codec::Inbound<::cosplay_codec::Event> for XdgPopup {
        type Enum = XdgPopupEvent;
        fn from_opaque(
            message: ::cosplay_codec::OpaqueMessage,
        ) -> Result<Self::Enum, ::cosplay_codec::IntoInboundError> {
            #[allow(clippy::match_single_binding)]
            match message.opcode() {
                <Configure as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(XdgPopupEvent::Configure)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<Configure>,
                        )
                }
                <PopupDone as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(XdgPopupEvent::PopupDone)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<PopupDone>,
                        )
                }
                <Repositioned as ::cosplay_codec::Message>::OP_CODE => {
                    message
                        .into_concrete()
                        .map(XdgPopupEvent::Repositioned)
                        .map_err(
                            ::cosplay_codec::IntoInboundError::from_decode::<
                                Repositioned,
                            >,
                        )
                }
                _ => Err(::cosplay_codec::IntoInboundError::UnknownOpcode(message)),
            }
        }
    }
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum Error {
        #[allow(clippy::doc_lazy_continuation)]
        /// Tried to grab after being mapped.
        InvalidGrab,
        /// Fallback variant for undocumented entry values.
        ///
        /// Stored as an i64 to accommodate for both i32 and u32 reprs.
        Other(i64),
    }
    impl ::cosplay_codec::Enumeration<u32> for Error {
        fn from_repr(repr: u32) -> Self {
            #[allow(clippy::match_single_binding)]
            match repr {
                0 => Error::InvalidGrab,
                other => Error::Other(other as i64),
            }
        }
        fn to_repr(&self) -> u32 {
            match self {
                Error::InvalidGrab => 0,
                Error::Other(other) => *other as u32,
            }
        }
    }
    impl ::cosplay_codec::Enumeration<i32> for Error {
        fn from_repr(repr: i32) -> Self {
            #[allow(clippy::match_single_binding)]
            match repr {
                0 => Error::InvalidGrab,
                other => Error::Other(other as i64),
            }
        }
        fn to_repr(&self) -> i32 {
            match self {
                Error::InvalidGrab => 0,
                Error::Other(other) => *other as i32,
            }
        }
    }
}

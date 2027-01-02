//! Servlet request state and deployment services shared by component and WAR hosts.
pub mod connection;
pub mod path;
pub mod realm;
pub mod routing;
pub mod tls;
pub mod transport;

use connection::RequestConnection;
use realm::Realm;
use routing::Routing;

/// The component host owns these values for the lifetime of its deployment.
pub trait Host {
    fn connection(&self) -> &RequestConnection;
    fn routes(&mut self) -> (&mut Routing, &RequestConnection);
    fn realm(&self) -> &Realm;
    fn realm_mut(&mut self) -> &mut Realm;
}
pub mod cookie;

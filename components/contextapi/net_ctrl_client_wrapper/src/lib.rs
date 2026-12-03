// SPDX-FileCopyrightText: Copyright 2026 secunet Security Networks AG <https://www.secunet.com>
//
// SPDX-License-Identifier: Apache-2.0

use bytes::Buf as _;
use hunt::ReqwestInjectMiddleware;
use reqwest_middleware::ClientBuilder;
use serde::{Deserialize, Serialize};
use tracing::error;

/// VlanId : Wrapper type for different VLAN IDs potentially used for different use cases.
#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct VlanId {
    /// Standard 802.1q ID.
    #[serde(rename = "vlan_id")]
    pub vlan_id: i32,
}

impl VlanId {
    /// Wrapper type for different VLAN IDs potentially used for different use cases.
    pub fn new(vlan_id: i32) -> VlanId {
        VlanId { vlan_id }
    }
}

/// Payload for switch initial setup.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SetupData {
    vlan_id_range: VlanIdRange,
}

impl SetupData {
    /// Create a new instance.
    pub fn new(vlan_id_range: VlanIdRange) -> Self {
        Self { vlan_id_range }
    }
}

/// Range of VLAN IDs to allocate during switch setup.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct VlanIdRange {
    /// First VLAN ID (inclusive) to allocate.
    start: u16,
    /// Last VLAN ID (inclusive) to allocate.
    end: u16,
}

impl VlanIdRange {
    /// Create a new instance.
    pub fn new(start: VlanId, end: VlanId) -> Self {
        Self {
            start: (start.vlan_id as u16),
            end: (end.vlan_id as u16),
        }
    }
}

/// Errors from sending requests to the NetCtrl API
#[derive(Debug, displaydoc::Display, thiserror::Error)]
#[non_exhaustive]
pub enum RequestError {
    /// failed to send request to NetCtrl
    InvalidRequest,

    /// failed to obtain valid response from NetCtrl
    InvalidResponse,
}

/// Wrapper type to identify a switch in a HWaaS setup
#[derive(Debug, Clone, serde::Deserialize)]
pub struct SwitchId {
    inner: String,
}

/// A high-level wrapper for the auto generated net_ctrl client.
#[derive(Clone)]
pub struct NetCtrlClient {
    base_path: String,
    client: reqwest_middleware::ClientWithMiddleware,
}

impl NetCtrlClient {
    /// Construct a new net ctrl client with the given base path.
    pub fn new(net_ctrl_base_path: String) -> Self {
        Self {
            base_path: net_ctrl_base_path,
            client: ClientBuilder::new(Default::default())
                .with(ReqwestInjectMiddleware)
                .build(),
        }
    }

    /// Generically perform a web request to the NetCtrl API.
    ///
    /// On success, the response body is returned as raw bytes.
    #[tracing::instrument(skip(self))]
    async fn handle_request<J>(
        &self,
        uri: String,
        method: reqwest::Method,
        payload: Option<J>,
    ) -> Result<bytes::Bytes, RequestError>
    where
        J: serde::Serialize + std::fmt::Debug,
    {
        let mut builder = self.client.request(method, &uri);
        if let Some(ref inner) = payload {
            builder = builder.json(inner);
        }

        let req = builder.build().map_err(|error| {
            error!(?error, "failed to assemble valid API request");
            RequestError::InvalidRequest
        })?;
        let resp = self.client.execute(req).await.map_err(|error| {
            error!(?error, "failed to perform API request");
            RequestError::InvalidRequest
        })?;
        let resp = resp.error_for_status().map_err(|error| {
            error!(?error, "got invalid response from NetCtrl API");
            RequestError::InvalidResponse
        })?;
        tracing::debug!(?resp, "NetCtrl API request successful");

        let value = resp.bytes().await.map_err(|error| {
            error!(?error, "failed to serialize NetCtrl response to user type");
            RequestError::InvalidResponse
        })?;

        Ok(value)
    }

    /// Connect the switch port to the network identified by `net_id`.
    pub async fn enable_port(
        &self,
        switch_port: &db_interaction::models::machines::SwitchPort,
        net_id: db_interaction::models::aliases::NetworkId,
    ) -> Result<(), RequestError> {
        let uri_str = format!(
            "{}/switches/{switch_id}/ports/{port_id}",
            self.base_path,
            port_id = switch_port.port,
            switch_id = switch_port.switch
        );
        let vlan_id: VlanId = VlanId::new(net_id.into());

        self.handle_request(uri_str, reqwest::Method::PUT, Some(vlan_id))
            .await
            .map(|_| ())
    }

    /// Disconnect the switch port from all networks.
    pub async fn disable_port(
        &self,
        switch_port: &db_interaction::models::machines::SwitchPort,
    ) -> Result<(), RequestError> {
        let uri_str = format!(
            "{}/switches/{switch_id}/ports/{port_id}",
            self.base_path,
            port_id = switch_port.port,
            switch_id = switch_port.switch
        );

        self.handle_request(uri_str, reqwest::Method::DELETE, None::<()>)
            .await
            .map(|_| ())
    }

    /// Configure valid VLAN networks on a test network switch.
    ///
    /// The VLAN range given to this function is made available on the named test network switch for
    /// use in subsequent networking setups. This function will only ever add VLANs not previously
    /// configured, it cannot remove them.
    pub async fn setup_vlan(
        &self,
        switch_id: SwitchId,
        setup_data: SetupData,
    ) -> Result<(), RequestError> {
        let uri_str = format!(
            "{}/switches/{switch_id}/setup",
            self.base_path,
            switch_id = switch_id.inner
        );

        self.handle_request(uri_str, reqwest::Method::POST, Some(setup_data))
            .await
            .map(|_| ())
    }

    /// Get the IDs of all available switches.
    pub async fn get_switches(&self) -> Result<Vec<SwitchId>, RequestError> {
        let uri_str = format!("{}/switches", self.base_path);

        let bytes = self
            .handle_request(uri_str, reqwest::Method::GET, None::<()>)
            .await?;
        let id_map: serde_json::value::Map<String, serde_json::Value> =
            serde_json::from_reader(bytes.reader()).unwrap();
        let ids = id_map
            .keys()
            .map(|k| SwitchId {
                inner: k.to_string(),
            })
            .collect::<Vec<_>>();
        Ok(ids)
    }
}

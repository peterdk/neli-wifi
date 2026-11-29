use crate::{Attrs, Nl80211Attr};
use neli::attr::Attribute;
use neli::err::DeError;

#[derive(Debug, Clone, Default, Eq, PartialEq)]
pub struct MloLink {
    pub link_id: u8,
    pub mac: Option<Vec<u8>>,
    pub frequency_mhz: Option<u32>,
    pub channel_width: Option<u32>,
    pub center_freq1_mhz: Option<u32>,
    pub center_freq2_mhz: Option<u32>,
    pub tx_power_mbm: Option<i32>,
    pub punct_bitmap: Option<u32>,
}

impl TryFrom<Attrs<'_, Nl80211Attr>> for MloLink {
    type Error = DeError;

    fn try_from(attrs: Attrs<'_, Nl80211Attr>) -> Result<Self, Self::Error> {
        let mut res = Self::default();
        res.link_id = attrs
            .get_attribute(Nl80211Attr::AttrMloLinkId)
            .unwrap()
            .get_payload_as()?;

        for attr in attrs.iter() {
            match attr.nla_type.nla_type {
                Nl80211Attr::AttrMac => res.mac = Some(attr.get_payload_as_with_len()?),
                Nl80211Attr::AttrWiphyFreq => res.frequency_mhz = Some(attr.get_payload_as()?),
                Nl80211Attr::AttrChannelWidth => res.channel_width = Some(attr.get_payload_as()?),
                Nl80211Attr::AttrCenterFreq1 => res.center_freq1_mhz = Some(attr.get_payload_as()?),
                Nl80211Attr::AttrCenterFreq2 => res.center_freq2_mhz = Some(attr.get_payload_as()?),
                Nl80211Attr::AttrWiphyTxPowerLevel => {
                    res.tx_power_mbm = Some(attr.get_payload_as()?)
                }
                Nl80211Attr::AttrPunctBitmap => res.punct_bitmap = Some(attr.get_payload_as()?),

                _ => (),
            }
        }
        Ok(res)
    }
}

#[cfg(test)]
mod test_interface {
    use super::*;
    use crate::attr::Nl80211Attr::*;
    use neli::attr::AttrHandle;
    use neli::genl::{AttrType, Nlattr};
    use neli::types::Buffer;

    fn new_attr(t: Nl80211Attr, d: Vec<u8>) -> Nlattr<Nl80211Attr, Buffer> {
        Nlattr {
            nla_len: (4 + d.len()) as _,
            nla_type: AttrType {
                nla_nested: false,
                nla_network_order: true,
                nla_type: t,
            },
            nla_payload: d.into(),
        }
    }

    #[test]
    fn test_parser() {
        let handler = vec![
            new_attr(AttrMloLinkId, vec![3, 0, 0, 0]),
            new_attr(AttrMac, vec![255, 255, 255, 255, 255, 255]),
            new_attr(AttrWiphyFreq, vec![108, 9, 0, 0]),
            new_attr(AttrCenterFreq1, vec![108, 10, 0, 0]),
            new_attr(AttrCenterFreq2, vec![108, 11, 0, 0]),
            new_attr(AttrChannelWidth, vec![1, 0, 0, 0]),
            new_attr(AttrPunctBitmap, vec![0, 1, 0, 0]),
            new_attr(AttrWiphyTxPowerLevel, vec![10, 1, 0, 0]),
        ];

        let mlo_link: MloLink = AttrHandle::new(handler.into_iter().collect())
            .try_into()
            .unwrap();
        let expected = MloLink {
            link_id: 3,
            mac: Some(vec![255, 255, 255, 255, 255, 255]),
            frequency_mhz: Some(u32::from_le_bytes([108, 9, 0, 0])),
            center_freq1_mhz: Some(u32::from_le_bytes([108, 10, 0, 0])),
            center_freq2_mhz: Some(u32::from_le_bytes([108, 11, 0, 0])),
            channel_width: Some(u32::from_le_bytes([1, 0, 0, 0])),
            punct_bitmap: Some(u32::from_le_bytes([0, 1, 0, 0])),
            tx_power_mbm: Some(i32::from_le_bytes([10, 1, 0, 0])),
        };

        assert_eq!(expected, mlo_link)
    }
}

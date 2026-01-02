use ethers::prelude::*;

abigen!(
    IERC1155,
    r#"[
        event TransferSingle(address indexed operator, address indexed from, address indexed to, uint256 id, uint256 value)
        event TransferBatch(address indexed operator, address indexed from, address indexed to, uint256[] ids, uint256[] values)
        function uri(uint256 id) external view returns (string)
        function balanceOf(address account, uint256 id) external view returns (uint256)
        function supportsInterface(bytes4 interfaceId) external view returns (bool)
    ]"#,
);

pub const ERC1155_INTERFACE_ID: [u8; 4] = [0xd9, 0xb6, 0x7a, 0x26];
pub const ERC165_INTERFACE_ID: [u8; 4] = [0x01, 0xff, 0xc9, 0xa7];

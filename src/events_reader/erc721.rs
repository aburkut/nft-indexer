use ethers::prelude::*;

abigen!(
    IERC721,
    r#"[
        event Transfer(address indexed from, address indexed to, uint256 indexed tokenId)
        function name() external view returns (string)
        function symbol() external view returns (string)
        function tokenURI(uint256 tokenId) external view returns (string)
        function ownerOf(uint256 tokenId) external view returns (address)
        function supportsInterface(bytes4 interfaceId) external view returns (bool)
        function totalSupply() external view returns (uint256)
    ]"#,
);

pub const ERC721_INTERFACE_ID: [u8; 4] = [0x80, 0xac, 0x58, 0xcd];
pub const ERC165_INTERFACE_ID: [u8; 4] = [0x01, 0xff, 0xc9, 0xa7];

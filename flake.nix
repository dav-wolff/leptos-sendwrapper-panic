{
	description = "Template rust project";
	
	inputs = {
		nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";
		flake-utils.url = "github:numtide/flake-utils";
		
		crane = {
			url = "github:ipetkov/crane";
		};
		
		fenix = {
			url = "github:nix-community/fenix";
			inputs.nixpkgs.follows = "nixpkgs";
		};
	};
	
	outputs = { self, nixpkgs, flake-utils, ... } @ inputs: let
		makeCraneLib = pkgs: let
			fenix = inputs.fenix.packages.${pkgs.system};
			## stable
			fenixChannel = fenix.stable;
			fenixChannelWasm = fenix.targets.wasm32-unknown-unknown.stable;
			fenixToolchain = fenix.combine [
				fenixChannel.rustc
				fenixChannel.cargo
				fenixChannel.rust-std
				fenixChannel.rust-docs
				fenixChannel.clippy
				fenixChannelWasm.rust-std
			];
		in (inputs.crane.mkLib pkgs).overrideToolchain fenixToolchain;
	in flake-utils.lib.eachDefaultSystem (system:
		let
			pkgs = import nixpkgs {
				inherit system;
			};
			craneLib = makeCraneLib pkgs;
		in {
			devShells.default = craneLib.devShell {
				packages = with pkgs; [
					cargo-leptos
					pkg-config
					rust-analyzer
				];
				
				env = {
					RUST_BACKTRACE = "1";
				};
			};
		}
	);
}

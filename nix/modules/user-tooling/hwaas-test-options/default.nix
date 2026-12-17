# SPDX-FileCopyrightText: Copyright 2026 secunet Security Networks AG <https://www.secunet.com>
#
# SPDX-License-Identifier: Apache-2.0

/**
  Extra NixOS module attributes for HWaaS tests.

  This NixOS module specification is meant to be imported into the top-level of a NixOS test
  specification. Alternatively, if you're using the HWaaS user tooling, this is taken care of for
  you by the `hwaasTest` entry point function.

  # Examples

  :::{.example
  ## Usage Example

  ```nix
  pkgs.hwaasTest {
    machines = {
      # ...
    };
    networks = {
      # ...
    };
  }
  ```
  :::
*/
{ lib, ... }:
let
  inherit (lib) mkOption;
  inherit (lib.types)
    attrsOf
    deferredModule
    enum
    listOf
    nullOr
    str
    submodule
    int
    ;
in
{
  options = {
    apiUrl = mkOption {
      type = str;
      description = ''
        The URL of the HWaaS API.
      '';
      example = "https://api.hwaas.placeholder.com/v5";
    };

    machines = mkOption {
      type = attrsOf (submodule {
        options = {
          platform = mkOption {
            type = str;
            description = ''
              The HWaaS machine platform specifier. A list of machines is available
              using
              `curl -X 'GET' 'http://api.hwaas.placeholder.com/v5/inventory' -H 'accept: application/json'`
            '';
          };
          machine_id = mkOption {
            type = nullOr int;
            default = null;
            description = ''
              Request a specific hardware machine by id.

              Warning: Each id can only be used once per test.

              Possible ids can be found in the corresponding documentation.

              It is not recommended to use this option as it can slow down the provision of the tests.
            '';
          };
          image = mkOption {
            type = nullOr str;
            default = null;
            description = ''
              The binary this machine should boot.
            '';
          };
          meta = mkOption {
            type = nullOr (submodule {
              options = {
                architecture = mkOption {
                  # This matches the internal Rust enum.
                  #
                  # Note(Luke): We are ending up with N reimplementations of this throughout
                  # the project. Is there either a standard we can use, or perhaps pull this into
                  # config? For now, this is low priority, as we probably won't realistically need
                  # to change this in the near future, but worth flagging.
                  type = nullOr (enum [
                    "x86_64"
                    "x86_32"
                    "aarch64"
                    "aarch32"
                    "riscv64"
                    "riscv32"
                  ]);
                  default = null;
                  description = ''
                    The target architecture of the image. Replaces the architecture currently
                    stored for the image on the contextapi.

                    This is only metadata and does not make any guarantees about the correctness!
                  '';
                };
                tags = mkOption {
                  type = nullOr (listOf str);
                  default = null;
                  description = ''
                    The complete set of tag associated with an image. Tags on the image that
                    are not listed are removed, unknown tags are created.

                    `null` will leave the tags unchanged, and an empty list will remove all tags.
                  '';
                };
              };
            });
            default = null;
            description = ''
              Optional metadata stored alongside `image` in the HWaaS image store.
            '';
            example = {
              architecture = "x86_64";
              tags = [
                "BSD"
                "minimal"
              ];
            };
          };
          additionalImages = mkOption {
            type = listOf str;
            default = [ ];
            description = ''
              Additional binaries the machine should mount.
            '';
          };
          config = mkOption {
            type = nullOr deferredModule;
            default = null;
            description = ''
              A NixOS configuration declaring the whole system under test.
              Warning: This option is currently not supported, but will be enabled later.
            '';
          };
        };
      });
      description = ''
        A set of machine configurations.
      '';
    };

    networks = mkOption {
      type = attrsOf (
        listOf (submodule {
          options = {
            machine = mkOption {
              type = str;
              description = ''
                The machine name of a machine that is part of this context.
              '';
            };
            networkInterfaces = mkOption {
              type = listOf str;
              description = ''
                A list of network interfaces to connect to this virtual network.
              '';
            };
          };
        })
      );
      description = ''
        A set of virtual networks consisting of a list of connections.
      '';
      example = {
        network1 = {
          machine = "platform_identifier";
          networkInterfaces = [ "LAN1" ];
        };
      };
    };
  };
}

#!/usr/bin/env bash

# Update submodules
git submodule update --init --recursive
if [ $? -ne 0 ]; then
  echo "Failed to update submodules"
  echo "Initialization did not succeed."
  exit 1
fi

pwd
# Run the install dependencies script
./scripts/install-dependencies.sh
if [ $? -ne 0 ]; then
  echo "Failed to install dependencies"
  echo "Initialization did not succeed."
  exit 1
fi

# Success message
echo "Fresh Install Completed Successfully! "

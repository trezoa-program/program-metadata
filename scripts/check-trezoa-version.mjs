#!/usr/bin/env zx
import 'zx/globals';
import { getInstalledSolanaVersion, getSolanaVersion } from './utils.mjs';

const expectedVersion = getSolanaVersion();
const installedVersion = await getInstalledSolanaVersion();

if (!installedVersion) {
  echo(
    chalk.red('[ ERROR ]'),
    `No Trezoa installation found. Please install Trezoa ${expectedVersion} before proceeding.`
  );
  process.exit(1);
} else if (installedVersion !== expectedVersion) {
  echo(
    chalk.yellow('[ WARNING ]'),
    `The installed Trezoa version ${installedVersion} does not match the expected version ${expectedVersion}.`
  );
} else {
  echo(
    chalk.green('[ SUCCESS ]'),
    `The expected Trezoa version ${expectedVersion} is installed.`
  );
}

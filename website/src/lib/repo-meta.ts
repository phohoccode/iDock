import { repository } from './release-data';

export type RepoMetadata = typeof repository;

export function loadRepoMetadata(): RepoMetadata {
  return repository;
}

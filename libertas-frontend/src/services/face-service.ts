import type { FaceRegion } from "@/domain/types";
import apiClient from "@/services/api-client";

export type AssignFacePayload = {
  person_id: string;
};

/**
 * Lists all detected face regions for a given media item.
 */
export const listFacesForMedia = async (
  mediaId: string,
): Promise<FaceRegion[]> => {
  const { data } = await apiClient.get(`/media/${mediaId}/faces`);
  return data;
};

/**
 * Assigns a face region to a person.
 */
export const assignFaceToPerson = async (
  faceId: string,
  payload: AssignFacePayload,
): Promise<FaceRegion> => {
  const { data } = await apiClient.put(`/faces/${faceId}/person`, payload);
  return data;
};
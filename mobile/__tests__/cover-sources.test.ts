// E113: the picture is asked for as it is (not edited, not re-encoded, its metadata not read, never as text), and Fotos is only
// asked for permission to add.
import * as ImagePicker from 'expo-image-picker';
import * as MediaLibrary from 'expo-media-library';

import { keepInPhotos, pickPicture } from '../src/features/writing/cover-sources';

const mockPickFile = jest.fn();
jest.mock('expo-file-system', () => ({ File: { pickFileAsync: () => mockPickFile() } }));
jest.mock('expo-image-picker', () => ({
  UIImagePickerPreferredAssetRepresentationMode: { Current: 'current' },
  launchImageLibraryAsync: jest.fn(),
  launchCameraAsync: jest.fn(),
  requestCameraPermissionsAsync: jest.fn(),
}));
jest.mock('expo-media-library', () => ({ requestPermissionsAsync: jest.fn(), Asset: { create: jest.fn() } }));

const AS_IT_IS = { allowsEditing: false, quality: 1, exif: false, base64: false, preferredAssetRepresentationMode: 'current' };
const asset = { canceled: false, assets: [{ uri: 'file:///app/tmp/A1.heic', fileName: 'IMG_1.HEIC' }] };

beforeEach(() => jest.clearAllMocks());

it('asks Fotos and the camera for the original', async () => {
  jest.mocked(ImagePicker.launchImageLibraryAsync).mockResolvedValue(asset as never);
  jest.mocked(ImagePicker.launchCameraAsync).mockResolvedValue({ canceled: true } as never);
  jest.mocked(ImagePicker.requestCameraPermissionsAsync).mockResolvedValue({ granted: true } as never);
  await expect(pickPicture('photos')).resolves.toEqual({ kind: 'picked', path: '/app/tmp/A1.heic', name: 'IMG_1.HEIC' });
  await expect(pickPicture('camera')).resolves.toEqual({ kind: 'cancelled' });
  expect(jest.mocked(ImagePicker.launchImageLibraryAsync).mock.calls[0]![0]).toMatchObject(AS_IT_IS);
  expect(jest.mocked(ImagePicker.launchCameraAsync).mock.calls[0]![0]).toMatchObject(AS_IT_IS);
});

it('says so when she does not let the camera be used', async () => {
  jest.mocked(ImagePicker.requestCameraPermissionsAsync).mockResolvedValue({ granted: false } as never);
  await expect(pickPicture('camera')).resolves.toEqual({ kind: 'denied' });
  expect(ImagePicker.launchCameraAsync).not.toHaveBeenCalled();
});

it('takes the copy Files hands over, under its own name', async () => {
  mockPickFile.mockResolvedValue({ canceled: false, result: { uri: 'file:///app/tmp/mi%20faro.png', name: 'mi faro.png' } });
  await expect(pickPicture('files')).resolves.toEqual({ kind: 'picked', path: '/app/tmp/mi faro.png', name: 'mi faro.png' });
});

it('asks only to add to Fotos, and gives it the file', async () => {
  jest.mocked(MediaLibrary.requestPermissionsAsync).mockResolvedValue({ granted: true } as never);
  await expect(keepInPhotos('/space/mi faro.png')).resolves.toBe('done');
  expect(MediaLibrary.requestPermissionsAsync).toHaveBeenCalledWith(true);
  expect(MediaLibrary.Asset.create).toHaveBeenCalledWith('file:///space/mi%20faro.png');
  jest.mocked(MediaLibrary.requestPermissionsAsync).mockResolvedValue({ granted: false } as never);
  await expect(keepInPhotos('/space/mi faro.png')).resolves.toBe('denied');
});

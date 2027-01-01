// The one typed client of the engine: what each domain can be asked, together.
import { shell } from './client/shell';
import { library } from './client/library';
import { tree } from './client/tree';
import { writing } from './client/writing';
import { roots } from './client/roots';
import { notebook } from './client/notebook';
import { material } from './client/material';
import { language } from './client/language';
import { voice } from './client/voice';
import { publishing } from './client/publishing';
import { documents } from './client/documents';
import { story } from './client/story';
import { team } from './client/team';
import { search } from './client/search';
import { bringIn } from './client/bring-in';
import { cloud } from './client/cloud';
import { phone } from './client/phone';

export const client = {
  ...shell,
  ...library,
  ...tree,
  ...writing,
  ...roots,
  ...notebook,
  ...material,
  ...language,
  ...voice,
  ...publishing,
  ...documents,
  ...story,
  ...team,
  ...search,
  ...bringIn,
  ...cloud,
  ...phone,
};

export type Client = typeof client;

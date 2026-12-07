package com.example;

import java.io.Serializable;
import java.util.LinkedList;
import java.util.List;
import java.util.Map;

public class MapListDemo implements Serializable {

  private static final long serialVersionUID = -4767938080447603164L;

  private Map<String, List<Integer>> values;

  public Map<String, List<Integer>> getValues() {
	return values;
  }

  public void setValues(Map<String, List<Integer>> values) {
	this.values = values;
  }

}
